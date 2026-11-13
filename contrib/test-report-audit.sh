#!/usr/bin/env bash

set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
test_dir=$(mktemp -d)
trap 'rm -f -- "$test_dir/empty" "$test_dir/report" "$test_dir/report2" "$test_dir/stdout" "$test_dir/stderr" "$test_dir/posts"; rmdir -- "$test_dir"' EXIT

export FORGEJO_API_URL=https://forgejo.invalid/api/v1
export FORGEJO_REPOSITORY=rust-bitcoin/corepc
export FORGEJO_TOKEN=test-token
export AUDIT_TEST_POSTS="$test_dir/posts"
: >"$AUDIT_TEST_POSTS"

curl() {
    local arg post=false
    for arg in "$@"; do
        [[ "$arg" == POST ]] && post=true
    done
    if $post; then
        printf '%s\n' "$*" >>"$AUDIT_TEST_POSTS"
        printf '%s\n' '{"html_url":"https://forgejo.invalid/issues/1"}'
    else
        printf '%s\n' '[]'
    fi
}
export -f curl

fail() { echo "$*" >&2; exit 1; }

run_report() {
    bash "$script_dir/report-audit.sh" "$@" >"$test_dir/stdout" 2>"$test_dir/stderr"
}

expect_failure() {
    local expected=$1
    shift
    if run_report "$@"; then
        fail "Expected reporting to fail for $*"
    fi
    if ! grep -Fq "$expected" "$test_dir/stderr"; then
        cat "$test_dir/stderr" >&2
        fail "Expected error containing: $expected"
    fi
    if grep -Fq 'No RustSec advisories to report' "$test_dir/stdout"; then
        fail "Failed reporting was presented as an advisory-free audit"
    fi
}

expect_success() {
    if ! run_report "$@"; then
        cat "$test_dir/stderr" >&2
        fail "Expected reporting to succeed for $*"
    fi
}

: >"$test_dir/empty"
expect_failure 'is empty or missing' "$test_dir/empty"
expect_failure 'is empty or missing' "$test_dir/missing"

cat >"$test_dir/report" <<'EOF'
      Loaded 1256 security advisories
warning: directory /tmp/advisory-db is locked, waiting for up to 300 seconds
    Scanning Cargo.lock for vulnerabilities (164 crate dependencies)
EOF
expect_success "$test_dir/report"
grep -Fxq 'No RustSec advisories to report' "$test_dir/stdout" || fail 'Clean audit was not reported'
expect_failure 'is empty or missing' "$test_dir/report" "$test_dir/empty"
printf '%s\n' 'Success No vulnerable packages found' >"$test_dir/report"
expect_success "$test_dir/report"
grep -Fxq 'No RustSec advisories to report' "$test_dir/stdout" || fail 'Clean audit was not reported'

printf '%s\n' 'unknown audit output' >"$test_dir/report"
expect_failure 'unrecognized cargo-audit output' "$test_dir/report"
printf '%s\n' 'Scanning Cargo.lock for vulnerabilities in an unrecognized format' >"$test_dir/report"
expect_failure 'unrecognized cargo-audit output' "$test_dir/report"
cat >"$test_dir/report" <<'EOF'
    Scanning Cargo.lock for vulnerabilities (1 crate dependencies)
An advisory in an unrecognized format
EOF
expect_failure 'unrecognized cargo-audit output' "$test_dir/report"
cat >"$test_dir/report" <<'EOF'
    Scanning Cargo.lock for vulnerabilities (1 crate dependencies)
warning: 1 allowed warning found
EOF
expect_failure 'inconsistent cargo-audit finding counts' "$test_dir/report"

cat >"$test_dir/report" <<'EOF'
    Scanning Cargo.lock for vulnerabilities (1 crate dependencies)
Crate:     paste
Version:   1.0.15
Warning:   unmaintained
Title:     paste is unmaintained
Date:      2024-10-07
warning: 1 allowed warning found
EOF
expect_failure 'incomplete cargo-audit finding' "$test_dir/report"

cat >"$test_dir/report" <<'EOF'
    Scanning Cargo.lock for vulnerabilities (1 crate dependencies)
Crate:     paste
Version:   1.0.15
Warning:   unmaintained
Title:     paste is unmaintained
Date:      2024-10-07
ID:        RUSTSEC-2024-0436
warning: 2 allowed warnings found
EOF
expect_failure 'inconsistent cargo-audit finding counts' "$test_dir/report"

cat >"$test_dir/report" <<'EOF'
    Scanning Cargo.lock for vulnerabilities (1 crate dependencies)
Crate:     paste
Version:   1.0.15
Warning:   unmaintained
Title:     paste is unmaintained
Date:      2024-10-07
ID:        RUSTSEC-2024-0436
EOF
expect_failure 'missing a cargo-audit finding summary' "$test_dir/report"

cat >"$test_dir/report" <<'EOF'
Crate:     paste
Version:   1.0.15
Title:     paste is unmaintained
Date:      2024-10-07
ID:        RUSTSEC-2024-0436
ID:        RUSTSEC-2024-0001
EOF
expect_failure 'incomplete cargo-audit finding' "$test_dir/report"

cat >"$test_dir/report" <<'EOF'
Crate:     example
Version:   1.0.0
Warning:   unknown-kind
Title:     Unknown warning
Date:      2024-01-01
ID:        RUSTSEC-2024-0001
EOF
expect_failure 'Unknown cargo-audit warning kinds' "$test_dir/report"
[[ ! -s "$AUDIT_TEST_POSTS" ]] || fail 'An invalid report created an issue'

cat >"$test_dir/report" <<'EOF'
Crate:     time
Version:   0.2.3
Warning:   yanked
EOF
expect_success "$test_dir/report"
grep -Fq 'Crate time was yanked; no issue will be created' "$test_dir/stdout" || fail 'Yanked warning was lost'
grep -Fxq 'No RustSec advisories to report' "$test_dir/stdout" || fail 'Yanked-only audit was not reported'
[[ ! -s "$AUDIT_TEST_POSTS" ]] || fail 'A yanked crate created an issue'

cat >"$test_dir/report" <<'EOF'
      Loaded 1256 security advisories
    Scanning Cargo.lock for vulnerabilities (6 crate dependencies)
Crate:     time
Version:   0.1.42
Title:     Potential segfault in the time crate
Date:      2020-11-18
ID:        RUSTSEC-2020-0071
URL:       https://rustsec.org/advisories/RUSTSEC-2020-0071
Solution:  Upgrade to >=0.2.23

Crate:     paste
Version:   1.0.15
Warning:   unmaintained
Title:     paste is unmaintained
Date:      2024-10-07
ID:        RUSTSEC-2024-0436

Crate:     net2
Version:   0.2.35
Warning:   unsound
Title:     net2 is unsound
Date:      2020-11-07
ID:        RUSTSEC-2020-0078

Crate:     personnummer
Version:   3.0.0
Warning:   notice
Title:     Input validation error
Date:      2020-09-04
ID:        RUSTSEC-2020-0166

Crate:     example
Version:   1.0.0
Warning:   informational
Title:     Informational advisory
Date:      2024-01-01
ID:        RUSTSEC-2024-0001

Crate:     time
Version:   0.2.3
Warning:   yanked

error: 1 vulnerability found!
EOF
printf '%s' 'warning: 5 allowed warnings found' >>"$test_dir/report"
cat >"$test_dir/report2" <<'EOF'
Crate:     time
Version:   0.1.42
Title:     Potential segfault in the time crate
Date:      2020-11-18
ID:        RUSTSEC-2020-0071
EOF
expect_success "$test_dir/report" "$test_dir/report2"
[[ $(wc -l <"$AUDIT_TEST_POSTS") -eq 5 ]] || fail 'Expected one issue per distinct advisory'
grep -Fq '"title":"RUSTSEC-2020-0071:' "$AUDIT_TEST_POSTS" || fail 'Missing vulnerability issue'
grep -Fq '"title":"RUSTSEC-2024-0436:' "$AUDIT_TEST_POSTS" || fail 'Missing warning issue'
grep -Fq '"title":"RUSTSEC-2020-0078:' "$AUDIT_TEST_POSTS" || fail 'Missing unsound warning issue'
grep -Fq '"title":"RUSTSEC-2020-0166:' "$AUDIT_TEST_POSTS" || fail 'Missing notice issue'
grep -Fq '"title":"RUSTSEC-2024-0001:' "$AUDIT_TEST_POSTS" || fail 'Missing informational issue'
grep -Fq 'Crate time was yanked; no issue will be created' "$test_dir/stdout" || fail 'Yanked warning was lost'
grep -Fq 'RUSTSEC-2020-0071 is already mentioned' "$test_dir/stdout" || fail 'Duplicate advisory was not skipped'

echo 'report-audit tests passed'
