// SPDX-License-Identifier: CC0-1.0

use core::fmt;

use bitcoin::{bip32, hex};

use crate::error::write_err;

/// Error when converting a `DeriveHdKey` type into the model type.
#[derive(Debug)]
pub enum DeriveHdKeyError {
    /// The `origin` field is not of the form `[fingerprint/path]`.
    OriginFormat,
    /// Conversion of the fingerprint in the `origin` field failed.
    OriginFingerprint(hex::HexToArrayError),
    /// Conversion of the derivation path in the `origin` field failed.
    OriginPath(bip32::Error),
    /// Conversion of the `xpub` field failed.
    Xpub(bip32::Error),
    /// Conversion of the `xpriv` field failed.
    Xpriv(bip32::Error),
}

impl fmt::Display for DeriveHdKeyError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Self::OriginFormat =>
                write!(f, "the `origin` field is not of the form `[fingerprint/path]`"),
            Self::OriginFingerprint(ref e) =>
                write_err!(f, "conversion of the fingerprint in the `origin` field failed"; e),
            Self::OriginPath(ref e) =>
                write_err!(f, "conversion of the derivation path in the `origin` field failed"; e),
            Self::Xpub(ref e) => write_err!(f, "conversion of the `xpub` field failed"; e),
            Self::Xpriv(ref e) => write_err!(f, "conversion of the `xpriv` field failed"; e),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for DeriveHdKeyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match *self {
            Self::OriginFormat => None,
            Self::OriginFingerprint(ref e) => Some(e),
            Self::OriginPath(ref e) => Some(e),
            Self::Xpub(ref e) => Some(e),
            Self::Xpriv(ref e) => Some(e),
        }
    }
}
