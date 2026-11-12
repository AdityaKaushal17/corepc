# 0.44.0 - 2026-11-12

- Require the explicit `download` feature to download electrs. Version features and
  `bitcoind_download` no longer enable it [#741](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/741)
- Change `downloaded_exe_path` from `Option<String>` to `anyhow::Result<String>`, checking
  that the executable exists and reporting `NoFeature` or `SkipDownload` when appropriate.
  Add `ElectrsD::from_downloaded` and `ElectrsD::from_downloaded_with_conf` [#741](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/741)
- Support `ELECTRSD_DOWNLOAD_DIR` and `ELECTRSD_TARBALL_FILE` to select the download directory
  or use a local archive [#741](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/741)
- Remove the `esplora_a33e97e1`, `legacy`, and `all_features` features. Version features now
  enable earlier versions, with the highest selected version taking precedence. Add `latest`
  for electrs v0.10.6 and change the default version to v0.8.10. `ElectrsD::wait_height` now
  requires `electrs_0_9_1` or later, so it is not available with the default features [#744](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/744)
- Raise the minimum `log` version to v0.4.8 to match the tested minimal lockfile [#746](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/746)
- Raise the minimum `nix` version to v0.31.2 with default features disabled and only
  `signal` explicitly enabled. `electrsd` no longer pulls in the unmaintained `pin-utils`
  through `nix` (RUSTSEC-2026-0441). `Error::Nix` exposes the new nix error type [#762](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/762)
- Upgrade to latest `bitcoind v0.44.0`, `corepc-regtest-client v0.19.0`, and `bitreq v0.4.4`,
  including the JSON-RPC redirect fix.

This is a semver-breaking release because of the feature changes, the `downloaded_exe_path`
signature, new error variants, and the public dependency upgrades. Enable `latest` to retain
the previous default electrs version and `wait_height`, and add `download` explicitly if
downloads are needed.

# 0.43.2 - 2026-10-20

- Upgrade to `bitreq v0.4.3` to pick up `webpki-roots v1.0.10` and `rustls-webpki v0.103.16`, which fixes RUSTSEC-2026-0381 and RUSTSEC-2026-0382.

# 0.43.1 - 2026-10-20

- Upgrade to `bitreq v0.4.2` to pick up `rustls v0.23.46`, which fixes RUSTSEC-2026-0346,
  RUSTSEC-2026-0348 and RUSTSEC-2026-0349

# 0.43.0 - 2026-10-20

- Use system `unzip` for electrs downloads, removing the `zip` dependency [#720](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/720)
- Upgrade to latest version of `bitcoind` and `corepc-regtest-client`

Automatic downloads now require `unzip` in `PATH`.

# 0.42.0 - 2026-09-17

- Only use the downloaded executable if it exists [#709](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/709)
- Wait after kill [#710](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/710)
- Bump `anyhow` dependency to fix RUSTSEC-2026-0190 [#651](https://github.com/rust-bitcoin/corepc/pull/651)
- Upgrade to latest version of `bitcoind` and `corepc-regtest-client`

# 0.41.0 - 2026-06-18

- Fix timeout for old versions [#617](https://github.com/rust-bitcoin/corepc/pull/617)
- Upgrade to latest version of `corepc-types`, `corepc-client`, and `bitcoind`

# 0.40.0 - 2026-05-26

With this release we now set the default feature to `electrs_0_10_6`.

- Include in workspace and CI [#570](https://github.com/rust-bitcoin/corepc/pull/570)
- Upgrade to latest version of `corepc-types`, `corepc-client`, and `bitcoind`

# 0.39.0 - 2026-05-12

- Update to use latest `bitcoind v0.39.0` and `corepc-client v0.14.0`.
- Fix the `bitcoind_23_2` feature to select the matching `bitcoind` feature [#573](https://github.com/rust-bitcoin/corepc/pull/573)

# 0.38.1 - 2026-05-01

- Fix typo in manifest `documentation` field.
- Fix stale documented way to depend on this crate.

# 0.38.0 - 2026-04-20

- Update to latest `bitcoind v0.38.0`, optional `bitreq v0.3.5`, and
  `corepc-client v0.13.0`.
- Separate Bitcoin Core binary downloading into a dedicated `bitcoind_download`
  feature [#559](https://github.com/rust-bitcoin/corepc/pull/559).

# 0.37.0 - 2026-04-16

- Import `electrsd` into the `corepc` repository [#542](https://github.com/rust-bitcoin/corepc/pull/542)
- Add support for Bitcoin Core 30.2 [#542](https://github.com/rust-bitcoin/corepc/pull/542)
- Update to `corepc-client v0.12.0` and the restored `bitcoind v0.37.0` crate [#542](https://github.com/rust-bitcoin/corepc/pull/542)
