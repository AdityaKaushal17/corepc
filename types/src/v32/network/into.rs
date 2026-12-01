// SPDX-License-Identifier: CC0-1.0

use bitcoin::hashes::sha256;
use bitcoin::hex;

use super::{ExportAsmap, GetNetworkInfo, GetNetworkInfoError, GetNetworkInfoInvBucket};
use crate::model;

impl ExportAsmap {
    /// Converts version specific type to a version nonspecific, more strongly typed type.
    pub fn into_model(self) -> Result<model::ExportAsmap, hex::HexToArrayError> {
        let file_hash = self.file_hash.parse::<sha256::Hash>()?;

        Ok(model::ExportAsmap { path: self.path, bytes_written: self.bytes_written, file_hash })
    }
}

impl GetNetworkInfo {
    /// Converts version specific type to a version nonspecific, more strongly typed type.
    pub fn into_model(self) -> Result<model::GetNetworkInfo, GetNetworkInfoError> {
        use GetNetworkInfoError as E;

        let relay_fee = crate::btc_per_kb(self.relay_fee).map_err(E::RelayFee)?;
        let incremental_fee = crate::btc_per_kb(self.incremental_fee).map_err(E::IncrementalFee)?;
        let inv_buckets = self
            .inv_buckets
            .into_iter()
            .map(|(direction, bucket)| (direction, bucket.into_model()))
            .collect();

        Ok(model::GetNetworkInfo {
            version: self.version,
            subversion: self.subversion,
            protocol_version: self.protocol_version,
            local_services: self.local_services,
            local_services_names: Some(self.local_services_names),
            local_relay: self.local_relay,
            time_offset: self.time_offset,
            tx_send_rate: Some(self.tx_send_rate),
            inv_buckets: Some(inv_buckets),
            connections: self.connections,
            connections_in: Some(self.connections_in),
            connections_out: Some(self.connections_out),
            network_active: self.network_active,
            networks: self.networks.into_iter().map(|n| n.into_model()).collect(),
            relay_fee,
            incremental_fee,
            local_addresses: self.local_addresses.into_iter().map(|a| a.into_model()).collect(),
            warnings: self.warnings,
        })
    }
}

impl GetNetworkInfoInvBucket {
    /// Converts version specific type to a version nonspecific, more strongly typed type.
    pub fn into_model(self) -> model::GetNetworkInfoInvBucket {
        model::GetNetworkInfoInvBucket {
            backlog: self.backlog,
            count_tok: self.count_tok,
            size_tok: self.size_tok,
        }
    }
}
