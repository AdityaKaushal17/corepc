// SPDX-License-Identifier: CC0-1.0

//! The JSON-RPC API for Bitcoin Core `v32` - control.
//!
//! Types for methods found under the `== Control ==` section of the API docs.

use serde::{Deserialize, Serialize};

/// Result of JSON-RPC method `getopenrpcinfo`.
///
/// > getopenrpcinfo ( show_hidden )
/// >
/// > Returns an OpenRPC document for currently available RPC commands.
/// >
/// > Arguments:
/// > 1. show_hidden    (boolean, optional, default=false) Also include hidden RPC commands and arguments.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct GetOpenRpcInfo {
    /// OpenRPC specification version.
    pub openrpc: String,
    /// Metadata about this JSON-RPC interface.
    pub info: OpenRpcInfo,
    /// Documented RPC methods.
    pub methods: Vec<OpenRpcMethod>,
}

/// Result of JSON-RPC method `rpc.discover`.
///
/// > rpc.discover
/// >
/// > Returns an OpenRPC schema as a description of this service.
///
/// This is the same document returned by `getopenrpcinfo` (with `show_hidden` set to false).
pub type RpcDiscover = GetOpenRpcInfo;

/// Metadata about the JSON-RPC interface. Part of `getopenrpcinfo`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct OpenRpcInfo {
    /// API title.
    pub title: String,
    /// Bitcoin Core version string.
    pub version: String,
    /// API description.
    pub description: String,
}

/// An RPC method description object. Part of `getopenrpcinfo`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct OpenRpcMethod {
    /// Method name.
    pub name: String,
    /// Method description.
    pub description: String,
    /// Method parameters.
    pub params: Vec<OpenRpcParam>,
    /// Method result.
    pub result: OpenRpcResult,
    /// RPC category.
    #[serde(rename = "x-bitcoin-category")]
    pub x_bitcoin_category: String,
}

/// A method parameter. Part of `getopenrpcinfo`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct OpenRpcParam {
    /// Parameter name.
    pub name: String,
    /// Whether the parameter is required.
    pub required: bool,
    /// JSON Schema for the parameter.
    pub schema: serde_json::Value,
    /// Parameter description.
    pub description: Option<String>,
    /// Alternative parameter names.
    #[serde(rename = "x-bitcoin-aliases")]
    pub x_bitcoin_aliases: Option<Vec<String>>,
    /// Whether the parameter is retained only for compatibility.
    #[serde(rename = "x-bitcoin-placeholder")]
    pub x_bitcoin_placeholder: Option<bool>,
    /// Whether the parameter can also be passed positionally.
    #[serde(rename = "x-bitcoin-also-positional")]
    pub x_bitcoin_also_positional: Option<bool>,
}

/// The result of a method. Part of `getopenrpcinfo`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct OpenRpcResult {
    /// Result name.
    pub name: String,
    /// JSON Schema for the result.
    ///
    /// Numeric schemas may include an `x-bitcoin-unit` property, a value of "amount" denotes a
    /// Bitcoin amount in BTC.
    pub schema: serde_json::Value,
}
