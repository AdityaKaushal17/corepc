// SPDX-License-Identifier: CC0-1.0

use bitcoin::bip32::{self, DerivationPath, Fingerprint, KeySource, Xpriv, Xpub};

use super::{AddHdKey, DeriveHdKey, DeriveHdKeyError};
use crate::model;

impl AddHdKey {
    /// Converts version specific type to a version nonspecific, more strongly typed type.
    pub fn into_model(self) -> Result<model::AddHdKey, bip32::Error> {
        let xpub = self.xpub.parse::<Xpub>()?;

        Ok(model::AddHdKey { xpub })
    }
}

impl DeriveHdKey {
    /// Converts version specific type to a version nonspecific, more strongly typed type.
    pub fn into_model(self) -> Result<model::DeriveHdKey, DeriveHdKeyError> {
        use DeriveHdKeyError as E;

        let origin = parse_key_origin(&self.origin)?;
        let xpub = self.xpub.parse::<Xpub>().map_err(E::Xpub)?;
        let xpriv = self.xpriv.map(|s| s.parse::<Xpriv>()).transpose().map_err(E::Xpriv)?;

        Ok(model::DeriveHdKey { origin, xpub, xpriv })
    }
}

/// Parses a key origin of the form `[fingerprint/path]` e.g., `[d34db33f/87h/0h/0h]`.
fn parse_key_origin(origin: &str) -> Result<KeySource, DeriveHdKeyError> {
    use DeriveHdKeyError as E;

    let inner =
        origin.strip_prefix('[').and_then(|s| s.strip_suffix(']')).ok_or(E::OriginFormat)?;
    let (fingerprint, path) = inner.split_once('/').unwrap_or((inner, ""));

    let fingerprint = Fingerprint::from_hex(fingerprint).map_err(E::OriginFingerprint)?;
    let path = path.parse::<DerivationPath>().map_err(E::OriginPath)?;

    Ok((fingerprint, path))
}
