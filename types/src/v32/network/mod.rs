// SPDX-License-Identifier: CC0-1.0

//! The JSON-RPC API for Bitcoin Core `v32` - network.
//!
//! Types for methods found under the `== Network ==` section of the API docs.

mod into;

use alloc::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use super::{GetNetworkInfoAddress, GetNetworkInfoError, GetNetworkInfoNetwork};

/// Result of JSON-RPC method `exportasmap`.
///
/// > exportasmap "path"
/// >
/// > Export the embedded ASMap data to a file. Any existing file at the path will be overwritten.
/// >
/// > Arguments:
/// > 1. path    (string, required) Path to the output file. If relative, will be prefixed by datadir.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct ExportAsmap {
    /// The absolute path that the ASMap data was written to.
    pub path: String,
    /// The number of bytes written to the file.
    pub bytes_written: u64,
    /// The SHA256 hash of the exported ASMap data.
    pub file_hash: String,
}

/// Result of the JSON-RPC method `getnetworkinfo`.
///
/// > getnetworkinfo
///
/// > Returns an object containing various state info regarding P2P networking.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct GetNetworkInfo {
    /// The server version.
    pub version: usize,
    /// The server subversion string.
    pub subversion: String,
    /// The protocol version.
    #[serde(rename = "protocolversion")]
    pub protocol_version: usize,
    /// The services we offer to the network (hex string).
    #[serde(rename = "localservices")]
    pub local_services: String,
    /// The services we offer to the network.
    #[serde(rename = "localservicesnames")]
    pub local_services_names: Vec<String>,
    /// `true` if transaction relay is requested from peers.
    #[serde(rename = "localrelay")]
    pub local_relay: bool,
    /// The time offset.
    #[serde(rename = "timeoffset")]
    pub time_offset: isize,
    /// Configured target for maximum number of transactions per second to send to inbound peers.
    pub tx_send_rate: u64,
    /// Transaction announcement rate limiting state, keyed by connection direction (inbound or
    /// outbound).
    pub inv_buckets: BTreeMap<String, GetNetworkInfoInvBucket>,
    /// The total number of connections.
    pub connections: usize,
    /// The number of inbound connections.
    pub connections_in: usize,
    /// The number of outbound connections.
    pub connections_out: usize,
    /// Whether p2p networking is enabled.
    #[serde(rename = "networkactive")]
    pub network_active: bool,
    /// Information per network.
    pub networks: Vec<GetNetworkInfoNetwork>,
    /// Minimum relay fee rate for transactions in BTC/kB.
    #[serde(rename = "relayfee")]
    pub relay_fee: f64,
    /// Minimum fee rate increment for mempool limiting or replacement in BTC/kB.
    #[serde(rename = "incrementalfee")]
    pub incremental_fee: f64,
    /// List of local addresses.
    #[serde(rename = "localaddresses")]
    pub local_addresses: Vec<GetNetworkInfoAddress>,
    /// Any network and blockchain warnings.
    pub warnings: Vec<String>,
}

/// Transaction announcement rate limiting state for a connection direction. Part of
/// `getnetworkinfo`.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct GetNetworkInfoInvBucket {
    /// Number of queued transactions to announce.
    pub backlog: u64,
    /// Tokens available to be consumed per-transaction.
    pub count_tok: f64,
    /// Tokens available to be consumed per-byte.
    pub size_tok: f64,
}
