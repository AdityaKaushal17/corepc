// SPDX-License-Identifier: CC0-1.0

//! Macros for implementing JSON-RPC methods on a client.
//!
//! Specifically this is methods found under the `== Wallet ==` section of the
//! API docs of Bitcoin Core `v32`.
//!
//! All macros require `Client` to be in scope.
//!
//! See or use the `define_jsonrpc_bitreq_client!` macro to define a `Client`.

/// Implements Bitcoin Core JSON-RPC API method `addhdkey`.
#[macro_export]
macro_rules! impl_client_v32__add_hd_key {
    () => {
        impl Client {
            pub fn add_hd_key(&self) -> Result<AddHdKey> { self.call("addhdkey", &[]) }
        }
    };
}

/// Implements Bitcoin Core JSON-RPC API method `derivehdkey`.
#[macro_export]
macro_rules! impl_client_v32__derive_hd_key {
    () => {
        impl Client {
            pub fn derive_hd_key(&self, path: &str) -> Result<DeriveHdKey> {
                self.call("derivehdkey", &[path.into()])
            }
        }
    };
}

/// Implements Bitcoin Core JSON-RPC API method `exportwatchonlywallet`.
#[macro_export]
macro_rules! impl_client_v32__export_watch_only_wallet {
    () => {
        impl Client {
            pub fn export_watch_only_wallet(
                &self,
                destination: &Path,
            ) -> Result<ExportWatchOnlyWallet> {
                self.call("exportwatchonlywallet", &[into_json(destination)?])
            }
        }
    };
}
