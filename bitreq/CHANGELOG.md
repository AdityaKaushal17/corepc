# 0.4.4 - 2026-11-12

* Raise the minimum `tokio` version to v1.51.6 to address RUSTSEC-2026-0386 [#745](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/745)
* Raise dependency floors to the versions tested by the minimal lockfile [#746](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/746)
* Update `openssl` to v0.10.78 in the minimal and recent workspace lockfiles, addressing
  RUSTSEC-2026-0463, RUSTSEC-2026-0473, RUSTSEC-2026-0475, RUSTSEC-2026-0478 and
  RUSTSEC-2026-0479 for those locked builds. This does not enforce v0.10.78 as a minimum for
  downstream `native-tls` builds [#762](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/762)

# 0.4.3 - 2026-10-20

* Bump `webpki-roots` to v1.0.10 and `rustls-webpki` to v0.103.16, which fixes RUSTSEC-2026-0381 and RUSTSEC-2026-0382.

# 0.4.2 - 2026-10-20

* Bump the rustls version to v0.23.46 to fix: RUSTSEC-2026-0348, RUSTSEC-2026-0349 and RUSTSEC-2026-0346

# 0.4.1 - 2026-10-20

* Flush requests before reading responses [#705](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/705)
* Retry requests on a stale socket when request-sending fails [#692](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/692)
* Ensure a cancelled request can't stall non-pipelined requests [#695](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/695)

# 0.4.0 - 2026-09-17

* Use `Duration` for `Request::with_timeout` [#642](https://github.com/rust-bitcoin/corepc/pull/642)
* Add SOCKS5 proxy support [#533](https://github.com/rust-bitcoin/corepc/pull/533)
* Bump `rustls` to `v0.23.45` and `rustls-webpki` to `v0.103.15` to address RUSTSEC-2026-0285 [#713](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/713)

# 0.3.7 - 2026-05-28

* Some pipeline fixes in `bitreq` [#584](https://github.com/rust-bitcoin/corepc/pull/584)

# 0.3.6 - 2026-05-26

* Gate `webpki_roots` import on `webpki-roots` [#597](https://github.com/rust-bitcoin/corepc/pull/597)

# 0.3.5 - 2026-04-20

* Fix `tokio-rustls` feature gating for async rustls support [#563](https://github.com/rust-bitcoin/corepc/pull/563)
* Bump `rustls` and related crates to latest versions to pick up recent fixes [#556](https://github.com/rust-bitcoin/corepc/pull/556)
* Derive `Hash` for `Url` so it can be used in hashed collections [#550](https://github.com/rust-bitcoin/corepc/pull/550)

# 0.3.4 - 2026-02-18

* Miscellaneous crate housekeeping [#504](https://github.com/rust-bitcoin/corepc/pull/504)

# 0.3.3 - 2026-02-12

* Make `Url::append_query_pairs` and `preserve_fragment_from` public methods [#500](https://github.com/rust-bitcoin/corepc/pull/500)

# 0.3.2 - 2026-02-10

* Fix issues with non-`std` builds and add `#[no_std]` attribute [#498](https://github.com/rust-bitcoin/corepc/pull/498)
* `Url` follow-ups [#491](https://github.com/rust-bitcoin/corepc/pull/491)
* Handle async pipelined request cancellation correctly [#488](https://github.com/rust-bitcoin/corepc/pull/488)
* Check utf-8 while deserializing JSON body [#486](https://github.com/rust-bitcoin/corepc/pull/486)
* Add `Url` type for parsing and validating URLs [#467](https://github.com/rust-bitcoin/corepc/pull/467)
* Expose all features in `docs.rs` builds [#466](https://github.com/rust-bitcoin/corepc/pull/466)

# 0.3.1 - 2026-01-19

* Add default size limits for headers, status line, and body [#463](https://github.com/rust-bitcoin/corepc/pull/463)

# 0.3.0 - 2026-01-16

* Fix a denial-of-service issue due to lack of bounding in response size [#452](https://github.com/rust-bitcoin/corepc/pull/452)
* Add support for `native-tls` in addition to `rustls` [#451](https://github.com/rust-bitcoin/corepc/pull/451)
* Support connection reuse via a `Client` object [#450](https://github.com/rust-bitcoin/corepc/pull/450)
* Make `async` native async rather than spawning a blocking task [#448](https://github.com/rust-bitcoin/corepc/pull/448)
* Remove `urlencoding` dependence [#424](https://github.com/rust-bitcoin/corepc/pull/424)
* Remove `punycode` dependency [#423](https://github.com/rust-bitcoin/corepc/pull/423)
* Remove unused `tokio` features [#421](https://github.com/rust-bitcoin/corepc/pull/421)

# 0.2.0 - 2025-10-31

* Re-implement `json-using-serde` feature [#398](https://github.com/rust-bitcoin/corepc/pull/398)
* Update MSRV to Rust `v1.75.0` [#405](https://github.com/rust-bitcoin/corepc/pull/405/)

# 0.1.0 - 2025-10-22

* Fork `minreq`, strip it down, and import it into the `corepc` repo.
  Rename to `bitreq` while doing so.

I forked `minreq` from the master branch 3 months ago and did not grab
the commit hash when forking, at the time the released version was 2.13.4
