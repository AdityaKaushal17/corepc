#!/usr/bin/env bash
# Creates Forgejo issues for the advisories in plain cargo-audit reports.
# Capture both cargo-audit stdout and stderr to include clean scans and summaries.
#
# Usage: report-audit.sh <cargo-audit output file>...

set -euo pipefail

if (($# == 0)); then
    echo "usage: report-audit.sh <cargo-audit output file>..." >&2
    exit 1
fi

api="${FORGEJO_API_URL:-${FORGEJO_SERVER_URL:-}/api/v1}/repos/${FORGEJO_REPOSITORY:-}/issues"

json_string() {
    local s=$1
    s=${s//\\/\\\\}
    s=${s//\"/\\\"}
    s=${s//$'\t'/\\t}
    s=${s//$'\r'/\\r}
    s=${s//$'\n'/\\n}
    printf '"%s"' "$s"
}

api_request() {
    curl -sSf --max-time 30 -H "Accept: application/json" \
        -H "Authorization: token ${FORGEJO_TOKEN}" "$@"
}

# Titles of all open and closed issues and pull requests, lowercased.
titles=""
titles_loaded=false
load_titles() {
    local page=1 response
    while :; do
        response=$(api_request "${api}?state=all&limit=50&page=${page}")
        if [[ "$response" =~ ^[[:space:]]*\[[[:space:]]*\][[:space:]]*$ ]]; then
            break
        fi
        if [[ "$response" != \[* ]]; then
            echo "Forgejo issue listing did not return a list" >&2
            return 1
        fi
        titles+=$(grep -o '"title":"\([^"\\]\|\\.\)*"' <<<"$response" || true)$'\n'
        page=$((page + 1))
    done
    titles=${titles,,}
    titles_loaded=true
}

already_reported() {
    grep -qE "(^|[^a-z0-9])${1,,}([^a-z0-9]|$)" <<<"$titles"
}

report_finding() {
    if [[ -z "$crate" || -z "$version" ]] ||
        [[ -z "$id" && "$warning" != yanked ]] ||
        [[ -n "$id" && ( -z "$advisory_title" || -z "$date" ) ]]; then
        echo "incomplete cargo-audit finding for crate '$crate' in '$report'" >&2
        return 1
    fi
    if [[ -z "$id" ]]; then
        echo "Crate $crate was yanked; no issue will be created"
        return 0
    fi
    case "$warning" in
        "" | unsound | notice | unmaintained | informational) ;;
        *)
            unknown+=("$warning")
            return 0
            ;;
    esac

    found=true
    if [[ -z "${FORGEJO_TOKEN:-}" ]]; then
        echo "FORGEJO_TOKEN is empty" >&2
        return 1
    fi
    if ! $titles_loaded; then
        load_titles
    fi
    if already_reported "$id"; then
        echo "$id is already mentioned in an issue or pull request"
        return 0
    fi

    local title="$id: $advisory_title" body
    body="> $advisory_title"$'\n\n'"| Details | |"$'\n'"| --- | --- |"$'\n'
    [[ -n "$warning" ]] && body+="| Status | $warning |"$'\n'
    body+="| Package | \`$crate\` |"$'\n'"| Version | \`$version\` |"$'\n'
    [[ -n "$url" ]] && body+="| URL | [$url]($url) |"$'\n'
    body+="| Date | $date |"$'\n'
    [[ -n "$solution" ]] && body+="| Solution | $solution |"$'\n'
    body+=$'\n'"See [advisory page](https://rustsec.org/advisories/$id.html) for additional details."

    local response html_url
    response=$(api_request -X POST -H "Content-Type: application/json" \
        -d "{\"title\":$(json_string "$title"),\"body\":$(json_string "$body")}" "$api")
    titles+=${title,,}$'\n'
    html_url=$(grep -o '"html_url":"[^"]*"' <<<"$response" | head -1 | cut -d'"' -f4 || true)
    echo "Created an issue for $id: $html_url"
}

reset_finding() { crate="" version="" warning="" advisory_title="" date="" id="" url="" solution=""; }

found=false
unknown=()
for report in "$@"; do
    if [[ ! -s "$report" ]]; then
        echo "audit report '$report' is empty or missing" >&2
        exit 1
    fi
    reset_finding
    in_finding=false
    saw_audit_status=false
    findings=0
    warnings=0
    vulnerability_summary=""
    warning_summary=""
    while IFS= read -r line || [[ -n "$line" ]]; do
        if [[ "$line" =~ ^[[:space:]]*Scanning[[:space:]]+.+[[:space:]]+for[[:space:]]+vulnerabilities[[:space:]]+\([0-9]+[[:space:]]+crate[[:space:]]+dependencies\)[[:space:]]*$ ]] ||
            [[ "$line" =~ ^[[:space:]]*Success[[:space:]]+No[[:space:]]+vulnerable[[:space:]]+packages[[:space:]]+found!?[[:space:]]*$ ]]; then
            saw_audit_status=true
            continue
        fi
        if [[ "$line" =~ ^error:[[:space:]]+([0-9]+)[[:space:]]+vulnerabilit(y|ies)[[:space:]]+found!?[[:space:]]*$ ]]; then
            vulnerability_summary=${BASH_REMATCH[1]}
            continue
        fi
        if [[ "$line" =~ ^warning:[[:space:]]+([0-9]+)[[:space:]]+allowed[[:space:]]+warnings?[[:space:]]+found[[:space:]]*$ ]]; then
            warning_summary=${BASH_REMATCH[1]}
            continue
        fi
        if $saw_audit_status &&
            { [[ "$line" =~ ^(error|warning): ]] ||
              { ! $in_finding && [[ ! "$line" =~ ^[[:space:]]*$ ]] && [[ ! "$line" =~ ^Crate:[[:space:]]+ ]]; }; }; then
            echo "audit report '$report' contains unrecognized cargo-audit output" >&2
            exit 1
        fi
        if [[ "$line" =~ ^([A-Za-z]+):[[:space:]]+(.*)$ ]]; then
            value=${BASH_REMATCH[2]}
            case "${BASH_REMATCH[1]}" in
                Crate)
                    if $in_finding; then
                        report_finding
                    fi
                    reset_finding
                    in_finding=true
                    crate=$value
                    findings=$((findings + 1))
                    ;;
                Version) version=$value ;;
                Warning)
                    if ! $in_finding || [[ -z "$value" || -n "$warning" ]]; then
                        echo "incomplete cargo-audit finding for crate '$crate' in '$report'" >&2
                        exit 1
                    fi
                    warning=$value
                    warnings=$((warnings + 1))
                    ;;
                Title) advisory_title=$value ;;
                Date) date=$value ;;
                ID)
                    if [[ -z "$value" || -n "$id" ]]; then
                        echo "incomplete cargo-audit finding for crate '$crate' in '$report'" >&2
                        exit 1
                    fi
                    id=$value
                    ;;
                URL) url=$value ;;
                Solution) solution=$value ;;
            esac
        fi
    done <"$report"
    if ! $saw_audit_status && ((findings == 0)); then
        echo "audit report '$report' contains unrecognized cargo-audit output" >&2
        exit 1
    fi
    if [[ -n "$vulnerability_summary" && "$vulnerability_summary" != "$((findings - warnings))" ]] ||
        [[ -n "$warning_summary" && "$warning_summary" != "$warnings" ]]; then
        echo "audit report '$report' has inconsistent cargo-audit finding counts" >&2
        exit 1
    fi
    if $saw_audit_status &&
        { [[ $((findings - warnings)) -gt 0 && -z "$vulnerability_summary" ]] ||
          [[ $warnings -gt 0 && -z "$warning_summary" ]]; }; then
        echo "audit report '$report' is missing a cargo-audit finding summary" >&2
        exit 1
    fi
    if $in_finding; then
        report_finding
    fi
done

if ((${#unknown[@]})); then
    echo "Unknown cargo-audit warning kinds: ${unknown[*]}" >&2
    exit 1
fi

$found || echo "No RustSec advisories to report"
