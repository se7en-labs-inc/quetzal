# Schema-7 migration verification — 2026-12-04

Branch `006-sqlite-schema-7`, based on Quetzal `d29107b`. Changes are uncommitted.
External source: `se7en-labs-inc/cardano-wallet`, tag `integration/20261030-2`,
peeled commit `d884985e1e756d23c7b087ea4dcf6c82bf5085c5`.
See `specs/006-sqlite-schema-7/research.md` for exact migration/serializer paths.

## Checks

- `nix develop -c cargo test --workspace --all-features`: 151 passed, 4 ignored,
  no failures. Includes five new schema-7 tests and retained schema-5 tests.
- `nix develop -c cargo clippy --workspace --all-targets --all-features -- --deny warnings`:
  passed.
- `nix develop -c cargo fmt --all -- --check`: passed.
- `git diff --check`: passed.
- `nix build --no-link --print-out-paths`: passed, including package checks;
  packaged `quetzal-migrate --help` passed.
- The explicitly selected ignored native test passed for all five families:
  `QUETZAL_OWNED_MIGRATION_FIXTURE=/home/sam/work/se7en/quetzal/.s04 nix develop -c cargo test -p quetzal-migrate native_five_family_snapshots_upgrade_to_schema7_and_keep_state_and_credentials -- --ignored --nocapture`.

The native test copies existing owned native SQLite fixtures, applies the actual
V6 durable-envelope migration and V7 address-mode update, then converts and
reopens each wallet. It independently compares UTxOs/history/total balance,
decrypts retained credentials with the fixture password, rejects an incorrect
password, checks retained envelopes and retry prohibition, and verifies original
source bytes remain unchanged. Covered families: Byron, Icarus, Shelley, Shelley
watch-only, shared. This is offline qualification of the schema changes; it does
not claim a fresh live integration-fork session, personal database migration,
complete dApp API compatibility or an independent conformance-suite rerun.

Focused tests exercise normal and collateral reservations, release through
expiry/forgetting, exact envelope preservation, no invented unbroadcast history,
fixed/increasing payment change selection after reopen, malformed claims/status
and unknown schema rejection. Runtime confirmation uses canonical history to
release imported reservations; source provenance is retained until forgetting.

## Failures encountered

Agentic-nix Git ingestion resolved fork master but failed loading its embedding
model (Ollama HTTP 500, NullResult). The user's authorized public source access
was used to read the actual integration-tag commit. No model-service changes.

Initial test-helper compilation used an incorrect key method name and an error
conversion incompatible with anyhow. These were corrected. The first fixture
SQL invocation began with a SQL comment interpreted by sqlite3 as an option;
prefixing the query with a PRAGMA corrected the helper. Final checks above ran
after these corrections and the final envelope-expiration validation.

## Deferred report

The user's immediate HTTP 500 on `GET /v2/network/parameters` at
`2026-12-04T05:05:43.916375Z` is retained verbatim in
`specs/005-responsive-runtime/research.md` for later investigation. No fix or
root-cause conclusion is included here.

## Package identity

Output: `/nix/store/lfkry9l5fgk0dlgxnf8h0gj70f1z6hxn-quetzal-0.1.0`.
SHA-256 of installed binaries:

- `quetzal`: `e28110b245cf7ff7efa03ea5b86fa25252f52f5c093062a2575ddf9f18baab9c`
- `quetzal-migrate`: `e8ea73a4d88fe2ec0fb198a13328c7e0235849c116b217f106995073f7ef8418`

SHA-256 of `git diff --binary -- Cargo.lock Cargo.toml crates` at qualification:
`6dc441f2ef370f316db9313d3115df7e8c201033e3c7638bd4280f63b579d2f6`.
New Rust/SQL files are included using Git intent-to-add. Documentation/evidence
edits after package creation do not affect the package's Cargo/crates fileset.
