// SPDX-License-Identifier: CC0-1.0

//! The JSON-RPC API for Bitcoin Core `v32` - wallet.
//!
//! Types for methods found under the `== Wallet ==` section of the API docs.

mod error;
mod into;

use serde::{Deserialize, Serialize};

pub use self::error::DeriveHdKeyError;

/// Result of the JSON-RPC method `addhdkey`.
///
/// > addhdkey ( "hdkey" )
/// >
/// > Add a BIP 32 HD key to the wallet that can be used with 'createwalletdescriptor'
/// >
/// > Arguments:
/// > 1. hdkey    (string, optional, default=Automatically generated new key) The BIP 32 extended private key to add. If none is provided, a randomly generated one will be added.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct AddHdKey {
    /// The xpub of the HD key that was added to the wallet.
    pub xpub: String,
}

/// Result of the JSON-RPC method `derivehdkey`.
///
/// > derivehdkey "path" ( {"private":bool,"hdkey":"str",...} )
/// >
/// > Derive extended public or private key from HD key in the wallet at a given path.
/// > Derivation uses wallet private key material.
/// >
/// > Requires wallet passphrase to be set with walletpassphrase call if wallet is encrypted.
/// >
/// > Arguments:
/// > 1. path       (string, required) BIP 32 derivation path with at least one hardened step.
/// > 2. options    (json object, optional) Options object that can be used to pass named arguments, listed below.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct DeriveHdKey {
    /// Fingerprint and path for use in descriptors e.g., `[d34db33f/87h/0h/0h]`.
    pub origin: String,
    /// The extended public key.
    pub xpub: String,
    /// The extended private key if "private" is true.
    #[serde(rename = "xprv")]
    pub xpriv: Option<String>,
}

/// Result of the JSON-RPC method `exportwatchonlywallet`.
///
/// > exportwatchonlywallet "destination"
/// >
/// > Creates a wallet file at the specified destination containing a watchonly version of the current wallet. This watchonly wallet contains the wallet's public descriptors, its transactions, and address book data. Descriptors that use hardened derivation will only have a limited number of derived keys included in the export due to hardened derivation requiring private keys. Descriptors with unhardened derivation do not have this limitation. The watchonly wallet can be imported into another node using 'restorewallet'.
/// >
/// > Arguments:
/// > 1. destination    (string, required) The path to the filename the exported watchonly wallet will be saved to
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "serde-deny-unknown-fields", serde(deny_unknown_fields))]
pub struct ExportWatchOnlyWallet {
    /// The full path that the file has been exported to.
    pub exported_file: String,
}
