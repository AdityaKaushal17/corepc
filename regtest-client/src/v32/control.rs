// SPDX-License-Identifier: CC0-1.0

//! Macros for implementing JSON-RPC methods on a client.
//!
//! Specifically this is methods found under the `== Control ==` section of the
//! API docs of Bitcoin Core `v32`.
//!
//! All macros require `Client` to be in scope.
//!
//! See or use the `define_jsonrpc_bitreq_client!` macro to define a `Client`.

/// Implements Bitcoin Core JSON-RPC API method `getopenrpcinfo`.
#[macro_export]
macro_rules! impl_client_v32__get_open_rpc_info {
    () => {
        impl Client {
            pub fn get_open_rpc_info(&self) -> Result<GetOpenRpcInfo> {
                self.call("getopenrpcinfo", &[])
            }
        }
    };
}

/// Implements Bitcoin Core JSON-RPC API method `rpc.discover`.
#[macro_export]
macro_rules! impl_client_v32__rpc_discover {
    () => {
        impl Client {
            pub fn rpc_discover(&self) -> Result<RpcDiscover> { self.call("rpc.discover", &[]) }
        }
    };
}
