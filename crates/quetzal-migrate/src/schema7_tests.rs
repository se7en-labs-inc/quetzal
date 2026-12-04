use super::*;
use crate::{convert, source};
use pallas_primitives::{conway, Fragment};
use pallas_txbuilder::{BuildConway, Input, StagingTransaction};
use quetzal_primitives::{AddressRole, Coin};
use quetzal_wallet::{
    db::{ChangeAddressMode, WalletDb},
    WalletService,
};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

fn sqlite() -> PathBuf {
    option_env!("QUETZAL_SQLITE3").unwrap_or("sqlite3").into()
}
fn sql(database: &Path, query: &str) -> Result<()> {
    let output = Command::new(sqlite())
        .args(["-init", "/dev/null", "-batch", "-bail"])
        .arg(database)
        .arg(format!("PRAGMA trusted_schema=OFF; {query}"))
        .output()?;
    ensure!(
        output.status.success(),
        "fixture SQL failed: {}",
        String::from_utf8_lossy(&output.stderr)
            .lines()
            .next()
            .unwrap_or("no diagnostic")
    );
    Ok(())
}
fn clock() -> Clock {
    Clock {
        genesis_start: 0,
        eras: vec![quetzal_network::statequery::EraTiming {
            start_slot: 0,
            start_epoch: 0,
            relative_millis: 0,
            slot_millis: 1000,
            epoch_length: 1000,
        }],
    }
}
fn load(path: &Path) -> Result<Tables> {
    source::Snapshot::copy(path)?.load(&sqlite())
}
fn migrate_fixture(database: &Path, original: &Tables) -> Result<()> {
    sql(
        database,
        include_str!("../tests/fixtures/integration-schema7.sql"),
    )?;
    for row in rows(original, "submissions") {
        if number(row, "status")? != 0 {
            continue;
        }
        let bytes = field(row, "tx")?.bytes()?;
        let tx = pallas_traverse::MultiEraTx::decode(&bytes)?;
        let wallet = WalletId::from_hex(text(row, "wallet_id")?)?.to_hex();
        let id = TxHash::from_hex(text(row, "tx_id")?)?.to_hex();
        let mut seen = HashSet::new();
        for (role, inputs) in [(0, tx.inputs()), (1, tx.collateral())] {
            for input in inputs {
                let reference = input.output_ref();
                let source = reference.hash().to_string();
                let index = reference.index();
                if seen.insert((source.clone(), index)) {
                    sql(database, &format!("INSERT INTO dapp_submission_input VALUES('{wallet}','{id}','{source}',{index},{role},1)"))?;
                }
            }
        }
    }
    if original.contains_key("seq_state") {
        sql(database, "UPDATE seq_state SET change_addr_mode='single_receiving' WHERE derivation_prefix='2147485500/2147485463/2147483648' AND change_addr_mode IN ('single','increasing')")?;
    }
    sql(
        database,
        "UPDATE database_schema_version SET version=7 WHERE name='schema'",
    )
}

struct Fixture {
    _root: tempfile::TempDir,
    path: PathBuf,
    id: WalletId,
}
impl Fixture {
    fn new() -> Result<Self> {
        let root = tempfile::tempdir()?;
        let private = quetzal_crypto::derive_icarus_master_key(&[61; 20], b"")?;
        let public = quetzal_crypto::shelley_account_key(&private, 0).public_key();
        let reward = public.derive(2)?.derive(0)?;
        let id = WalletId(*pallas_crypto::hash::Hasher::<160>::hash(
            &public.to_raw_bytes(),
        ));
        let path = root.path().join(format!("she.{id}.sqlite"));
        let key = hex::encode(hex::encode(public.to_raw_bytes()).as_bytes());
        let reward = hex::encode(hex::encode(reward.to_raw_bytes()).as_bytes());
        sql(&path, &format!("
          CREATE TABLE database_schema_version(name TEXT,version INTEGER);
          INSERT INTO database_schema_version VALUES('schema',5);
          CREATE TABLE wallet(wallet_id TEXT,creation_time TEXT,name TEXT,passphrase_last_updated_at TEXT,passphrase_scheme TEXT,genesis_hash TEXT,genesis_start TEXT);
          INSERT INTO wallet VALUES('{id}','2026-12-04T00:00:00Z','owned schema fixture',NULL,NULL,'{}','1970-01-01T00:00:00Z');
          CREATE TABLE seq_state(wallet_id TEXT,external_gap INTEGER,internal_gap INTEGER,account_xpub BLOB,policy_xpub BLOB,reward_xpub BLOB,derivation_prefix TEXT,change_addr_mode TEXT);
          INSERT INTO seq_state VALUES('{id}',2,2,X'{key}',NULL,X'{reward}','2147485500/2147485463/2147483648','increasing');
          CREATE TABLE checkpoint(wallet_id TEXT,slot INTEGER,header_hash TEXT,block_height INTEGER);
          INSERT INTO checkpoint VALUES('{id}',100,'{}',1);
          CREATE TABLE seq_state_address(wallet_id TEXT,slot INTEGER,address TEXT,address_ix INTEGER,role TEXT,status TEXT);
          CREATE TABLE utxo(wallet_id TEXT,slot INTEGER,input_tx_id TEXT,input_index INTEGER,output_address TEXT,output_coin INTEGER);
          CREATE TABLE submissions(wallet_id TEXT,tx_id TEXT,tx BLOB,expiration INTEGER,status INTEGER,acceptance INTEGER,slot INTEGER,block_height INTEGER,resubmitted INTEGER);
        ", "00".repeat(32), "01".repeat(32)))?;
        for (role, label) in [(0, "utxo_external"), (1, "utxo_internal")] {
            for index in 0..2 {
                let address = quetzal_address::shelley::base_address_for_role(
                    &public,
                    role,
                    index,
                    0,
                    pallas_addresses::Network::Testnet,
                )?;
                let encoded = hex::encode(
                    address
                        .as_str()
                        .parse::<pallas_addresses::Address>()?
                        .to_vec(),
                );
                sql(&path, &format!("INSERT INTO seq_state_address VALUES('{id}',100,'{encoded}',{index},'{label}','unused')"))?;
                if role == 0 {
                    let hash = format!("{:02x}", index + 2).repeat(32);
                    let amount = if index == 0 { 5_000_000 } else { 3_000_000 };
                    sql(
                        &path,
                        &format!(
                            "INSERT INTO utxo VALUES('{id}',100,'{hash}',0,'{encoded}',{amount})"
                        ),
                    )?;
                }
            }
        }
        let original = load(&path)?;
        migrate_fixture(&path, &original)?;
        Ok(Self {
            _root: root,
            path,
            id,
        })
    }
    fn input(&self) -> Result<quetzal_wallet::db::import::ImportedWallet> {
        convert::wallet(
            &load(&self.path)?,
            self.path
                .file_name()
                .and_then(|s| s.to_str())
                .context("fixture path")?,
            &clock(),
            &"00".repeat(32),
            pallas_addresses::Network::Testnet,
        )
    }
    fn add_active(&self) -> Result<TxHash> {
        let raw = StagingTransaction::new()
            .network_id(0)
            .fee(10)
            .input(Input::new([2; 32].into(), 0))
            .invalid_from_slot(1000)
            .build_conway_raw()
            .map_err(|e| anyhow::anyhow!("fixture transaction: {e}"))?
            .tx_bytes
            .0;
        let mut tx = conway::Tx::decode_fragment(&raw)
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;
        tx.transaction_body.collateral =
            pallas_primitives::NonEmptySet::from_vec(vec![conway::TransactionInput {
                transaction_id: [3; 32].into(),
                index: 0,
            }]);
        let bytes = tx
            .encode_fragment()
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;
        let id = TxHash(quetzal_wallet::txsize::body_hash(&bytes).map_err(anyhow::Error::msg)?);
        sql(&self.path, &format!("INSERT INTO dapp_submission VALUES('{}','{id}',X'{}',1000,1,0,3,NULL,NULL,NULL,NULL)", self.id, hex::encode(bytes)))?;
        for (hash, role) in [("02".repeat(32), 0), ("03".repeat(32), 1)] {
            sql(
                &self.path,
                &format!(
                    "INSERT INTO dapp_submission_input VALUES('{}','{id}','{hash}',0,{role},1)",
                    self.id
                ),
            )?;
        }
        Ok(id)
    }
}

#[tokio::test]
async fn schema7_sqlite_reopens_with_exact_provenance_claims_and_no_automatic_broadcast(
) -> Result<()> {
    let fixture = Fixture::new()?;
    let id = fixture.add_active()?;
    let before = std::fs::read(&fixture.path)?;
    let input = fixture.input()?;
    ensure!(
        input.pending.is_empty() && input.history.is_empty(),
        "unbroadcast history invented"
    );
    assert_eq!(input.metadata.balance_available, Coin::ZERO);
    assert_eq!(input.metadata.balance_total, Coin(8_000_000));
    assert_eq!(
        input.change_address_mode,
        ChangeAddressMode::SingleReceiving
    );
    let root = tempfile::tempdir()?;
    let target = root.path().join("target");
    {
        let db = WalletDb::open(target.to_str().context("path")?)?;
        db.import_wallet(&input)?;
        crate::verify(&db, &input)?;
        assert_eq!(
            db.imported_submissions(&fixture.id)?,
            input.durable_submissions
        );
        assert!(!db.pending_retry_allowed(&fixture.id, &id)?);
    }
    let service = WalletService::new(target.to_str().context("path")?)?;
    assert!(service.available_utxos(&fixture.id).await?.is_empty());
    assert_eq!(
        service.get_balance(&fixture.id).await?,
        (Coin::ZERO, Coin(8_000_000))
    );
    assert!(!service.pending_retry_allowed(&fixture.id, &id)?);
    service.delete_pending(&fixture.id, &id).await?;
    assert_eq!(service.available_utxos(&fixture.id).await?.len(), 2);
    assert_eq!(
        service.get_balance(&fixture.id).await?,
        (Coin(8_000_000), Coin(8_000_000))
    );
    ensure!(
        std::fs::read(&fixture.path)? == before,
        "source SQLite changed"
    );
    Ok(())
}

#[test]
fn schema7_profiles_and_claims_fail_closed() -> Result<()> {
    let fixture = Fixture::new()?;
    fixture.add_active()?;
    sql(
        &fixture.path,
        "UPDATE dapp_submission_input SET active=0 WHERE role=1",
    )?;
    assert!(fixture.input().is_err());
    sql(
        &fixture.path,
        "UPDATE dapp_submission_input SET active=1; UPDATE dapp_submission SET status=7",
    )?;
    assert!(fixture.input().is_err());
    sql(
        &fixture.path,
        "UPDATE dapp_submission SET status=0; UPDATE seq_state SET change_addr_mode='unknown'",
    )?;
    assert!(fixture.input().is_err());
    sql(
        &fixture.path,
        "UPDATE database_schema_version SET version=8",
    )?;
    assert!(source::version(&load(&fixture.path)?).is_err());
    sql(
        &fixture.path,
        "UPDATE database_schema_version SET version=7; DROP TABLE dapp_submission_input",
    )?;
    assert!(source::version(&load(&fixture.path)?).is_err());
    Ok(())
}

#[test]
fn schema7_preserves_mode_and_funded_wallet_without_submission_rows() -> Result<()> {
    let fixture = Fixture::new()?;
    let input = fixture.input()?;
    assert_eq!(input.metadata.balance_available, Coin(8_000_000));
    assert_eq!(
        input.change_address_mode.fixed_path(),
        Some((AddressRole::External, 0))
    );
    for (mode, expected) in [
        ("single", AddressRole::Internal),
        ("single_receiving", AddressRole::External),
    ] {
        sql(
            &fixture.path,
            &format!("UPDATE seq_state SET change_addr_mode='{mode}'"),
        )?;
        let input = fixture.input()?;
        assert_eq!(input.change_address_mode.fixed_path(), Some((expected, 0)));
    }
    Ok(())
}

#[tokio::test]
async fn imported_modes_select_the_expected_payment_change_after_reopen() -> Result<()> {
    use quetzal_network::statequery::ProtocolParams;
    use quetzal_wallet::payment::{Payment, TransactionOptions};
    let fixture = Fixture::new()?;
    sql(
        &fixture.path,
        "UPDATE seq_state_address SET status='used' WHERE address_ix=0",
    )?;
    let parameters = ProtocolParams {
        min_fee_a: 44,
        min_fee_b: 155381,
        max_tx_size: 16384,
        ada_per_utxo_byte: 4310,
        key_deposit: 2_000_000,
        pool_deposit: 500_000_000,
        desired_pool_number: 3,
        max_collateral_inputs: 3,
        collateral_percentage: 150,
        max_value_size: 5000,
        memory_price: 0.0577,
        step_price: 0.0000721,
        era: 6,
    };
    for (mode, role, index) in [
        ("increasing", AddressRole::Internal, 1),
        ("single", AddressRole::Internal, 0),
        ("single_receiving", AddressRole::External, 0),
    ] {
        sql(
            &fixture.path,
            &format!("UPDATE seq_state SET change_addr_mode='{mode}'"),
        )?;
        let input = fixture.input()?;
        let root = tempfile::tempdir()?;
        let target = root.path().join("target");
        {
            let db = WalletDb::open(target.to_str().context("path")?)?;
            db.import_wallet(&input)?;
        }
        let service = WalletService::new(target.to_str().context("path")?)?;
        let built = service
            .construct_payment(
                &fixture.id,
                &[Payment {
                    address: input.addresses[0].address.0.clone(),
                    amount: Coin(2_000_000),
                    assets: Default::default(),
                }],
                &parameters,
                TransactionOptions {
                    start: 0,
                    expiry: 1000,
                    network: 0,
                    metadata: None,
                    mint: None,
                    staking: None,
                },
            )
            .await?;
        let (change, _) = built.change.context("fixture requires change")?;
        assert_eq!((change.path.role, change.path.address_ix), (role, index));
        let decoded = pallas_traverse::MultiEraTx::decode(&built.cbor)?;
        ensure!(
            decoded.outputs().iter().any(|output| output
                .address()
                .is_ok_and(|address| address.to_string() == change.address.0)),
            "change missing from CBOR"
        );
    }
    Ok(())
}

#[tokio::test]
async fn imported_claims_release_on_expiry_without_reauthorizing() -> Result<()> {
    let fixture = Fixture::new()?;
    let id = fixture.add_active()?;
    let input = fixture.input()?;
    let root = tempfile::tempdir()?;
    let target = root.path().join("target");
    {
        let db = WalletDb::open(target.to_str().context("path")?)?;
        db.import_wallet(&input)?;
        let mut metadata = db.get_wallet(&fixture.id)?.context("wallet")?;
        metadata.tip_slot = 1001;
        db.update_wallet(&metadata)?;
        db.flush()?;
    }
    let service = WalletService::new(target.to_str().context("path")?)?;
    assert_eq!(service.available_utxos(&fixture.id).await?.len(), 2);
    assert!(!service.pending_retry_allowed(&fixture.id, &id)?);
    Ok(())
}

#[test]
#[ignore = "requires QUETZAL_OWNED_MIGRATION_FIXTURE with stopped native fixture"]
fn native_five_family_snapshots_upgrade_to_schema7_and_keep_state_and_credentials() -> Result<()> {
    let root = PathBuf::from(std::env::var("QUETZAL_OWNED_MIGRATION_FIXTURE")?);
    let genesis: serde_json::Value = serde_json::from_slice(&std::fs::read(
        root.join("runtime/cluster/byron-genesis.json"),
    )?)?;
    let shelley: serde_json::Value = serde_json::from_slice(&std::fs::read(
        root.join("runtime/cluster/shelley-genesis.json"),
    )?)?;
    let clock = Clock {
        genesis_start: genesis["startTime"].as_u64().context("start")?,
        eras: vec![quetzal_network::statequery::EraTiming {
            start_slot: 0,
            start_epoch: 0,
            relative_millis: 0,
            slot_millis: (shelley["slotLength"].as_f64().context("slot")? * 1000.0) as u64,
            epoch_length: shelley["epochLength"].as_u64().context("epoch")?,
        }],
    };
    let hash = hex::encode(pallas_crypto::hash::Hasher::<256>::hash(
        &serde_json::to_vec(&genesis)?,
    ));
    let paths = source::inventory(&root.join("reference/database"))?;
    ensure!(paths.len() == 5, "expected five owned native families");
    for path in paths {
        let before = std::fs::read(&path)?;
        let snapshot = source::Snapshot::copy(&path)?;
        let original = snapshot.load(&sqlite())?;
        let filename = path
            .file_name()
            .and_then(|s| s.to_str())
            .context("filename")?;
        let baseline = convert::wallet(
            &original,
            filename,
            &clock,
            &hash,
            pallas_addresses::Network::Testnet,
        )?;
        migrate_fixture(&snapshot.database, &original)?;
        let updated = snapshot.load(&sqlite())?;
        assert_eq!(source::version(&updated)?, 7);
        let input = convert::wallet(
            &updated,
            filename,
            &clock,
            &hash,
            pallas_addresses::Network::Testnet,
        )?;
        ensure!(
            input.metadata.balance_total == baseline.metadata.balance_total,
            "total balance changed"
        );
        ensure!(
            quetzal_primitives::cbor_encode(&input.history)?
                == quetzal_primitives::cbor_encode(&baseline.history)?,
            "native history changed"
        );
        ensure!(
            quetzal_primitives::cbor_encode(&input.utxos)?
                == quetzal_primitives::cbor_encode(&baseline.utxos)?,
            "native UTxOs changed"
        );
        if let Some(key) = &input.credentials {
            let _secret = key.decrypt(b"public-native-migration-password")?;
            ensure!(
                key.decrypt(b"wrong-password").is_err(),
                "wrong password authenticated"
            );
        }
        let destination = tempfile::tempdir()?;
        {
            let db = WalletDb::open(destination.path().to_str().context("path")?)?;
            db.import_wallet(&input)?;
        }
        let db = WalletDb::open(destination.path().to_str().context("path")?)?;
        crate::verify(&db, &input)?;
        for record in &input.durable_submissions {
            assert!(!db.pending_retry_allowed(&input.metadata.id, &record.id)?);
        }
        ensure!(std::fs::read(&path)? == before, "native source changed");
        eprintln!(
            "native {:?}: schema 7, {} UTxOs, {} history records, {} durable envelopes",
            input.metadata.wallet_type,
            input.utxos.len(),
            input.history.len(),
            input.durable_submissions.len()
        );
    }
    Ok(())
}
