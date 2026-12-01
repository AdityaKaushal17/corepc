// SPDX-License-Identifier: CC0-1.0

//! Macros for implementing JSON-RPC methods on a client.
//!
//! Specifically this is methods found under the `== Network ==` section of the
//! API docs of Bitcoin Core `v32`.
//!
//! All macros require `Client` to be in scope.
//!
//! See or use the `define_jsonrpc_bitreq_client!` macro to define a `Client`.

/// Implements Bitcoin Core JSON-RPC API method `exportasmap`.
#[macro_export]
macro_rules! impl_client_v32__export_asmap {
    () => {
        impl Client {
            pub fn export_asmap(&self, path: &Path) -> Result<ExportAsmap> {
                self.call("exportasmap", &[into_json(path)?])
            }
        }
    };
}
