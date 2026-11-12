# 0.19.0 - 2026-11-12

- Upgrade to latest `corepc-types v0.17.0`, `jsonrpc v0.21.1`, and `bitreq v0.4.4`.
- Pick up the redirect fix in the JSON-RPC bitreq transport [#739](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/739)
- Raise the minimum `bitcoin` version to v0.32.8 and align dependency floors with the tested
  minimal lockfile [#746](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/746)

This is a semver-breaking release because `corepc-types` is re-exported and its public API
has changed.

# 0.18.0 - 2026-10-20

- Make the leaf modules of each version module `pub(crate)` [#715](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/715)

# 0.17.0 - 2026-09-17

- Initial release. The blocking, version-specific JSON-RPC clients were split out of the
  [`corepc-client`](https://crates.io/crates/corepc-client) crate (previously the `client-sync`
  feature and the `corepc_client::client_sync` module) into this dedicated crate [#681](https://git.rust-bitcoin.org/rust-bitcoin/corepc/pulls/681)
