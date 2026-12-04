//! Typed provenance retained from the integration wallet's durable submissions.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChangeAddressMode {
    #[default]
    Increasing,
    SingleChange,
    SingleReceiving,
}
impl ChangeAddressMode {
    pub fn fixed_path(self) -> Option<(quetzal_primitives::AddressRole, u32)> {
        use quetzal_primitives::AddressRole;
        match self {
            Self::Increasing => None,
            Self::SingleChange => Some((AddressRole::Internal, 0)),
            Self::SingleReceiving => Some((AddressRole::External, 0)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedClaim {
    pub input: UtxoId,
    /// 0 = normal; 1 = collateral. Reference inputs never reserve funds.
    pub role: u8,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedSubmission {
    pub id: TxHash,
    pub cbor: Vec<u8>,
    pub expiration: Option<u64>,
    pub authorized: bool,
    /// Pinned source enumeration: authorized, broadcasting, submitted, rejected,
    /// outcome unknown, in ledger, expired (0 through 6).
    pub status: u8,
    pub attempt_generation: u64,
    pub broadcast_generation: Option<u64>,
    pub broadcast_started: Option<String>,
    pub acceptance: Option<u64>,
    pub rejection_code: Option<String>,
    pub claims: Vec<ImportedClaim>,
}
impl ImportedSubmission {
    pub fn is_active(&self) -> bool {
        matches!(self.status, 0 | 1 | 2 | 4)
    }
    pub fn validate(&self) -> Result<(), WalletError> {
        let invalid = || WalletError::TxBuild("invalid imported durable submission".into());
        if self.status > 6
            || crate::txsize::body_hash(&self.cbor).map_err(|_| invalid())? != self.id.0
        {
            return Err(invalid());
        }
        let tx = pallas_traverse::MultiEraTx::decode(&self.cbor).map_err(|_| invalid())?;
        if self.expiration != tx.ttl() {
            return Err(invalid());
        }
        let input_id = |input: pallas_traverse::MultiEraInput<'_>| {
            let reference = input.output_ref();
            Ok(UtxoId::new(
                TxHash(**reference.hash()),
                u32::try_from(reference.index()).map_err(|_| invalid())?,
            ))
        };
        let normal: HashSet<_> = tx
            .inputs()
            .into_iter()
            .map(input_id)
            .collect::<Result<_, WalletError>>()?;
        let collateral: HashSet<_> = tx
            .collateral()
            .into_iter()
            .map(input_id)
            .collect::<Result<_, WalletError>>()?;
        let mut unique = HashSet::new();
        let mut active = HashSet::new();
        for claim in &self.claims {
            let owned = match claim.role {
                0 => normal.contains(&claim.input),
                1 => collateral.contains(&claim.input),
                _ => false,
            };
            if !owned
                || !unique.insert((claim.input.clone(), claim.role))
                || claim.active && (!self.is_active() || !active.insert(claim.input.clone()))
            {
                return Err(invalid());
            }
        }
        if self.is_active()
            && normal
                .union(&collateral)
                .any(|input| !active.contains(input))
        {
            return Err(invalid());
        }
        Ok(())
    }
}

pub(crate) fn submission_key(id: &TxHash) -> Vec<u8> {
    let mut key = b"durable:".to_vec();
    key.extend(id.0);
    key
}

pub(super) fn claim_key(id: &TxHash) -> Vec<u8> {
    let mut key = b"claimed:".to_vec();
    key.extend(id.0);
    key
}

#[derive(Serialize, Deserialize)]
pub(super) struct Reservation {
    pub id: TxHash,
    pub expiration: Option<u64>,
    pub inputs: Vec<UtxoId>,
}

impl WalletDb {
    pub fn change_address_mode(&self, wallet: &WalletId) -> Result<ChangeAddressMode, WalletError> {
        self.keys_tree(wallet)?
            .get(b"change_address_mode")?
            .map(|bytes| cbor_decode(&bytes).map_err(WalletError::from))
            .transpose()
            .map(|mode| mode.unwrap_or_default())
    }

    pub fn imported_submissions(
        &self,
        wallet: &WalletId,
    ) -> Result<Vec<ImportedSubmission>, WalletError> {
        self.db
            .open_tree(format!("migration:{wallet}"))?
            .scan_prefix(b"durable:")
            .map(|row| {
                let (_, bytes) = row?;
                Ok(cbor_decode(&bytes)?)
            })
            .collect()
    }

    /// Importing source authorization is not permission for a new broadcast.
    pub fn pending_retry_allowed(
        &self,
        wallet: &WalletId,
        id: &TxHash,
    ) -> Result<bool, WalletError> {
        Ok(!self
            .db
            .open_tree(format!("migration:{wallet}"))?
            .contains_key(submission_key(id))?)
    }

    pub(crate) fn imported_reserved_inputs(
        &self,
        wallet: &WalletId,
    ) -> Result<Vec<UtxoId>, WalletError> {
        let slot = self.get_wallet(wallet)?.map(|m| m.tip_slot).unwrap_or(0);
        let submissions = self.db.open_tree(format!("submissions:{wallet}"))?;
        let mut reserved = Vec::new();
        // The active-claim index avoids decoding every archived envelope on a
        // summary read. Full provenance is read only by inspection/verification.
        for row in self
            .db
            .open_tree(format!("migration:{wallet}"))?
            .scan_prefix(b"claimed:")
        {
            let (_, bytes) = row?;
            let record: Reservation = cbor_decode(&bytes)?;
            if record.expiration.is_some_and(|expiry| slot > expiry)
                || !submissions.contains_key(record.id.0)?
                || self
                    .get_tx(wallet, &record.id)?
                    .is_some_and(|tx| tx.status == quetzal_primitives::TxStatus::InLedger)
            {
                continue;
            }
            reserved.extend(record.inputs);
        }
        Ok(reserved)
    }
}
