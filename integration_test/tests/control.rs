// SPDX-License-Identifier: CC0-1.0

//! Tests for methods found under the `== Control ==` section of the API docs.

#![allow(non_snake_case)] // Test names intentionally use double underscore.

use bitcoind::vtype::*;
use integration_test::{BitcoinD, BitcoinDExt as _, Wallet}; // All the version specific types.

#[test]
fn control__get_memory_info() {
    let node = BitcoinD::with_wallet(Wallet::None, &[]);
    let _: GetMemoryInfoStats = node.client.get_memory_info().unwrap();
}

#[test]
#[cfg(not(feature = "v31_and_below"))]
fn control__get_open_rpc_info() {
    let node = BitcoinD::with_wallet(Wallet::None, &[]);
    let json: GetOpenRpcInfo = node.client.get_open_rpc_info().expect("getopenrpcinfo");
    assert!(json.methods.iter().any(|method| method.name == "getopenrpcinfo"));
}

#[test]
#[cfg(not(feature = "v17"))]
fn control__get_rpc_info() {
    let node = BitcoinD::with_wallet(Wallet::None, &[]);
    let _ = node.client.get_rpc_info().unwrap();
}

#[test]
fn control__help() {
    let node = BitcoinD::with_wallet(Wallet::None, &[]);
    let _: String = node.client.help().unwrap();
}

#[test]
#[cfg(feature = "v31_and_below")] // TODO(v32): Logging categories changed.
fn control__logging() {
    let node = BitcoinD::with_wallet(Wallet::None, &[]);
    let _: Logging = node.client.logging().unwrap();
}

#[test]
#[cfg(not(feature = "v31_and_below"))]
fn control__rpc_discover() {
    let node = BitcoinD::with_wallet(Wallet::None, &[]);
    let json: RpcDiscover = node.client.rpc_discover().expect("rpc.discover");
    assert!(json.methods.iter().any(|method| method.name == "rpc.discover"));

    // Same document as `getopenrpcinfo` without hidden RPCs.
    let open_rpc_info = node.client.get_open_rpc_info().expect("getopenrpcinfo");
    assert_eq!(json, open_rpc_info);
}

#[test]
fn control__stop() {
    let node = BitcoinD::with_wallet(Wallet::None, &[]);
    let _: String = node.client.stop().unwrap();
}

#[test]
fn control__uptime() {
    let node = BitcoinD::with_wallet(Wallet::None, &[]);
    let _: u32 = node.client.uptime().unwrap();
}
