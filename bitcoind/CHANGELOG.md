# 0.44.0 - 2026-11-12

- Check that the downloaded executable exists before returning its path, allowing `exe_path`
  to fall back to `PATH` when it is missing [#741](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/741)
- Raise the minimum `log` version to v0.4.8 and `tempfile` to v3.7.0 to match the tested
  minimal lockfile [#746](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/746)
- Upgrade to latest `corepc-regtest-client v0.19.0` and `bitreq v0.4.4`, including the JSON-RPC
  redirect fix.

This is a semver-breaking release because the re-exported `corepc-regtest-client` and
`corepc-types` APIs have changed.

# 0.43.2 - 2026-10-20

- Upgrade to `bitreq v0.4.3` to pick up `webpki-roots v1.0.10` and `rustls-webpki v0.103.16`, which fixes RUSTSEC-2026-0381 and RUSTSEC-2026-0382.

# 0.43.1 - 2026-10-20

- Upgrade to `bitreq v0.4.2` to pick up `rustls v0.23.46`, which fixes RUSTSEC-2026-0346,
  RUSTSEC-2026-0348 and RUSTSEC-2026-0349

# 0.43.0 - 2026-10-20

- Use system `tar` for Bitcoin Core downloads, removing the `tar`, `flate2`, and `zip`
  dependencies [#720](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/720)
- Upgrade to latest version of `corepc-regtest-client`

The `download` feature now requires `tar` in `PATH` (`gzip` is also needed with GNU tar).

# 0.42.0 - 2026-09-17

- Add support for Bitcoin Core v31.1 [#671](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/671)
- Use `corepc-regtest-client` for the regtest clients [#681](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/681)
- Bump `anyhow` dependency to fix RUSTSEC-2026-0190 [#651](https://github.com/rust-bitcoin/corepc/pull/651)
- Upgrade to latest version of `corepc-regtest-client`

# 0.41.0 - 2026-06-18

- Improve bitcoind multithreading [#632](https://github.com/rust-bitcoin/corepc/pull/632)
- Make `latest` feature enable Core 31 [#615](https://github.com/rust-bitcoin/corepc/pull/615)
- Upgrade to latest version of `corepc-types` and `corepc-client`

# 0.40.0 - 2026-05-26

- Add initial support for Bitcoin Core v31 [#598](https://github.com/rust-bitcoin/corepc/pull/598)
- Upgrade to latest version of `corepc-types` and `corepc-client`

In this release we remove support for Bitcoin Core `v27.0`, `v27.1`,
`v28.0`, and `v28.1`. We still support the latest point release of
these two versions: `v27.2` and `v28.2`.

# 0.39.0 - 2026-05-12

- Update to use latest `corepc-client v0.14.0`.
- Reap the `bitcoind` process in `Drop` by calling `wait` after shutdown [#585](https://github.com/rust-bitcoin/corepc/pull/585)
- Extract `libexec/bitcoin-node` and `bin/bitcoin-cli` alongside `bitcoind` [#572](https://github.com/rust-bitcoin/corepc/pull/572)
- Fix stale `corepc-node` references in the crate documentation [#574](https://github.com/rust-bitcoin/corepc/pull/574)

# 0.38.0 - 2026-04-20

- Update to use latest `bitreq v0.3.5`.
- Update to use latest `corepc-client v0.13.0`.

# 0.37.0 - 2026-04-16

This release continues the `corepc-node` history under the restored `bitcoind`
crate name. The rename back to `bitcoind` happened in
[#542](https://github.com/rust-bitcoin/corepc/pull/542).
Version `0.37.0` was chosen to continue past the older standalone `bitcoind`
crate releases that existed before this repository.

- Add support for Bitcoin Core 30.2 [#542](https://github.com/rust-bitcoin/corepc/pull/542)

# 0.12.0 - 2026-04-13

- Bump MSRV to 1.75.0 [#405](https://github.com/rust-bitcoin/corepc/pull/405)
- Update to use latest `client v0.12.0`.
- Add support for Bitcoin Core 30.0

# 0.11.0 - 2025-11-18

**NON-EXISTENT**

Turns out we prepped this release then forgot to pull the trigger
because of a fix that had to be done upstream.

Just bump straight to `v0.12.0` to stay in sync with the other corepc crates.

# 0.10.1 2025-11-18

- Remove `doc_auto_cfg` to fix build on docs.rs

# 0.10.0 - 2025-10-07

- Update to use latest `client v0.10.0`.

# 0.9.0 - 2025-09-11

The `types v0.9.0` release adds support for **all** remaining documented
Core RPC methods. These are then pickup up in the update of `client`.

- Update to use the new `client v0.9.0`.
- Fix race condition in node start up [#213](https://github.com/rust-bitcoin/corepc/pull/213)
- Fix build on macOS. Only codesign bitcoind if necessary [#309](https://github.com/rust-bitcoin/corepc/pull/309)
- Add support for Core `v28.2` [#279](https://github.com/rust-bitcoin/corepc/pull/279)

# 0.8.0 - 2025-05-21

- Add support for Bitcoin Core 29.0 [#131](https://github.com/rust-bitcoin/corepc/pull/131)
- Add support for Core version 28.1 [#184](https://github.com/rust-bitcoin/corepc/pull/184)
- Add support for Bitcoin Core 0.17.2 [#128](https://github.com/rust-bitcoin/corepc/pull/128)
- Upgrade `zip` in light of RUSTSEC-2020-0071 [#143](https://github.com/rust-bitcoin/corepc/pull/143)
- Drop default features for `zip` [#130](https://github.com/rust-bitcoin/corepc/pull/130)

# 0.7.1 - 2025-05-05

- backport: bump zip in light of RUSTSEC-2020-0071 [#145](https://github.com/rust-bitcoin/corepc/pull/145)

# 0.7.0 - 2025-04-04

- Retry initial client connections [#111](https://github.com/rust-bitcoin/corepc/pull/111)

# 0.6.1 - 2025-03-11

- Fix the docs.rs build [#92](https://github.com/rust-bitcoin/corepc/pull/92)

# 0.6.0 - 2025-03-07

- Remove `default` feature [#45](https://github.com/rust-bitcoin/corepc/pull/45)
- Reduce number of supported minor versions [#27](https://github.com/rust-bitcoin/corepc/pull/27)
- Enable running multiple Core v28 nodes [#46](https://github.com/rust-bitcoin/corepc/pull/46)

# 0.5.0 - 2024-12-16

- Rename `BitcoinD` to `Node`
- Add support for Bitcoin Core v27.2

# 0.4.0 - 2024-11-14

- Add support for Bitcoin Core v28
- Re-name the repository from `rust-bitcoind-json-rpc` to `corepc`.
- Re-name the crate from `bitcoind-json-rpc-regtest` to `corepc-node`.

# 0.3.0 - 2024-06-21

- Call `into_model` when creating/loading wallet.

# 0.2.1 - 2024-06-17

Do various little fixes to try and make the docs on `Client` more legible, specifically to alleviate
confusion around the flag on `docs.rs` that says "Available on crate feature 26_0 only."

# 0.2.0 - 2024-06-13

- Use Bitcoin Core 0.17.1 (0.17.2 seems to not exist and have been a mistake).

# 0.1.0 - 2024-06-13

Initial release, this is an import of `bitcoind v.036.0`.
