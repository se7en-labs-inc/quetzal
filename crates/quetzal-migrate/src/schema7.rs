//! integration/20261030-2 (d884985e1e75): durable envelopes and input claims.
#[cfg(test)]
#[path = "schema7_tests.rs"]
mod tests;
use crate::{
    convert::{field, index, number, rows, text, Clock},
    source::{Row, Tables},
};
use anyhow::{ensure, Context, Result};
use quetzal_primitives::{Checkpoint, PendingTx, TxHash, UtxoId, WalletId};
use quetzal_wallet::db::{ImportedClaim, ImportedSubmission};
use std::collections::{HashMap, HashSet};

fn optional_number(row: &Row, name: &str) -> Result<Option<u64>> {
    if field(row, name)?.kind == "null" {
        Ok(None)
    } else {
        Ok(Some(number(row, name)?))
    }
}
fn optional_text(row: &Row, name: &str) -> Result<Option<String>> {
    if field(row, name)?.kind == "null" {
        Ok(None)
    } else {
        Ok(Some(text(row, name)?.into()))
    }
}
fn boolean(row: &Row, name: &str) -> Result<bool> {
    let value = number(row, name)?;
    ensure!(value <= 1, "invalid durable boolean {name}");
    Ok(value == 1)
}

pub(crate) struct DurableImport {
    pub submissions: Vec<PendingTx>,
    pub pending: Vec<PendingTx>,
    pub records: Vec<ImportedSubmission>,
}

pub(crate) fn submissions(
    tables: &Tables,
    wallet: &WalletId,
    checkpoint: &Checkpoint,
    clock: &Clock,
    legacy: Vec<PendingTx>,
) -> Result<DurableImport> {
    let mut claims = HashMap::<TxHash, Vec<ImportedClaim>>::new();
    for row in rows(tables, "dapp_submission_input") {
        ensure!(
            text(row, "wallet_id")? == wallet.to_hex(),
            "foreign durable claim wallet"
        );
        let id = TxHash::from_hex(text(row, "tx_id")?)?;
        claims.entry(id).or_default().push(ImportedClaim {
            input: UtxoId::new(
                TxHash::from_hex(text(row, "source_tx_id")?)?,
                index(row, "source_index")?,
            ),
            role: number(row, "role")?.try_into()?,
            active: boolean(row, "active")?,
        });
    }
    let mut metadata = HashMap::new();
    for row in rows(tables, "tx_meta") {
        metadata.insert(TxHash::from_hex(text(row, "tx_id")?)?, row);
    }
    let mut by_id: HashMap<_, _> = legacy.into_iter().map(|tx| (tx.id.clone(), tx)).collect();
    let mut pending = Vec::new();
    let mut records = Vec::new();
    let mut unique = HashSet::new();
    for row in rows(tables, "dapp_submission") {
        ensure!(
            text(row, "wallet_id")? == wallet.to_hex(),
            "foreign durable submission wallet"
        );
        let id = TxHash::from_hex(text(row, "tx_id")?)?;
        ensure!(unique.insert(id.clone()), "duplicate durable submission");
        let record = ImportedSubmission {
            id: id.clone(),
            cbor: field(row, "tx")?.bytes()?,
            expiration: optional_number(row, "expiration")?,
            authorized: boolean(row, "authorized")?,
            status: number(row, "status")?.try_into()?,
            attempt_generation: number(row, "attempt_generation")?,
            broadcast_generation: optional_number(row, "broadcast_generation")?,
            broadcast_started: optional_text(row, "broadcast_started")?,
            acceptance: optional_number(row, "acceptance")?,
            rejection_code: optional_text(row, "rejection_code")?,
            claims: claims.remove(&id).unwrap_or_default(),
        };
        record
            .validate()
            .context("invalid durable source envelope or claims")?;
        let old = by_id.get(&id);
        if let Some(old) = old {
            ensure!(
                old.cbor == record.cbor,
                "legacy/durable envelope bytes differ"
            );
        }
        let meta = metadata.get(&id);
        let slot = meta
            .map(|row| number(row, "slot"))
            .transpose()?
            .or(old.map(|tx| tx.submitted_slot))
            .unwrap_or(checkpoint.slot);
        let height = meta
            .map(|row| number(row, "block_height"))
            .transpose()?
            .or(old.map(|tx| tx.submitted_height))
            .unwrap_or(checkpoint.block_height);
        let tx = PendingTx {
            id: id.clone(),
            cbor: record.cbor.clone(),
            expiry_slot: record.expiration,
            submitted_at: old
                .map(|tx| tx.submitted_at.clone())
                .unwrap_or(clock.reference(slot)?.2),
            submitted_slot: slot,
            submitted_height: height,
            latest_submission_slot: old.and_then(|tx| tx.latest_submission_slot),
        };
        if let Some(meta) = meta {
            if text(meta, "status")? == "pending" {
                ensure!(
                    record.is_active(),
                    "pending history conflicts with durable terminal state"
                );
                pending.push(tx.clone());
            }
        }
        by_id.insert(id, tx);
        records.push(record);
    }
    ensure!(claims.is_empty(), "orphan durable input claims");
    for row in rows(tables, "tx_meta") {
        if text(row, "status")? == "pending" {
            let id = TxHash::from_hex(text(row, "tx_id")?)?;
            ensure!(
                pending.iter().any(|tx| tx.id == id),
                "pending history has no active durable submission"
            );
        }
    }
    let mut submissions: Vec<_> = by_id.into_values().collect();
    submissions.sort_by_key(|tx| tx.id.0);
    records.sort_by_key(|record| record.id.0);
    Ok(DurableImport {
        submissions,
        pending,
        records,
    })
}
