-- Test-only transformations from integration/20261030-2, d884985e1e75.
-- Applied only to private fixture snapshots, never to an original wallet.
BEGIN IMMEDIATE;
CREATE TABLE dapp_submission (
 wallet_id BLOB NOT NULL, tx_id BLOB NOT NULL, tx BLOB NOT NULL,
 expiration INTEGER, authorized INTEGER NOT NULL, status INTEGER NOT NULL,
 attempt_generation INTEGER NOT NULL, broadcast_generation INTEGER,
 broadcast_started TEXT, acceptance INTEGER, rejection_code TEXT,
 PRIMARY KEY(wallet_id,tx_id),
 FOREIGN KEY(wallet_id) REFERENCES wallet(wallet_id) ON DELETE CASCADE
);
CREATE TABLE dapp_submission_input (
 wallet_id BLOB NOT NULL, tx_id BLOB NOT NULL, source_tx_id BLOB NOT NULL,
 source_index INTEGER NOT NULL, role INTEGER NOT NULL, active INTEGER NOT NULL,
 PRIMARY KEY(wallet_id,tx_id,source_tx_id,source_index,role),
 FOREIGN KEY(wallet_id,tx_id) REFERENCES dapp_submission(wallet_id,tx_id) ON DELETE CASCADE
);
CREATE UNIQUE INDEX dapp_submission_claim ON dapp_submission_input
 (wallet_id,source_tx_id,source_index) WHERE active=1;
INSERT INTO dapp_submission
 (wallet_id,tx_id,tx,expiration,authorized,status,attempt_generation,
 broadcast_generation,broadcast_started,acceptance,rejection_code)
 SELECT wallet_id,tx_id,tx,expiration,0,
 CASE status WHEN 0 THEN 4 WHEN 1 THEN 5 ELSE 6 END,
 0,NULL,NULL,acceptance,NULL FROM submissions;
UPDATE database_schema_version SET version=6 WHERE name='schema';
COMMIT;
-- Live input claims are reconstructed and checked from the original envelope
-- by the Rust test helper, matching V6's normal/collateral traversal.
