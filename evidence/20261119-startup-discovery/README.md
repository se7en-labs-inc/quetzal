# Automatic wallet discovery correction — 2026-11-19

Worktree `005-responsive-runtime`, based on merged master `9d34529`. Correction
is uncommitted. No new CLI flag or separate migration source is introduced.

The launcher can pass the wallet state directory or its `quetzal.sled` child.
When the child is absent, startup discovers sibling wallet `.sqlite` files and
uses the existing conversion engine before binding the API. `.sqlite.v5.bak`,
`.sqlite.v6.bak` and `stake-pools.sqlite` are ignored.

An existing sled directory prevents migration. Valid stores without an import
receipt are reusable; optional receipts retain completion/network validation.
Incomplete, conflicting and redirected layouts still fail without replacement.
No changes to the converter's supported SQLite schemas are included.

## Validation

- Workspace/all-feature tests: **146 passed, zero failed, three explicit external
  fixture ignores**. `workspace-tests.log`.
- Explicitly selected retained native SQLite fixture test: all five wallet
  families convert, reopen and retain credential authentication. This uses owned
  stopped fixtures at `.s04`, never personal wallets. `native-fixtures.log`.
- Formatting and strict workspace/all-target/all-feature Clippy pass.
- Nix package build (including package tests) passes:
  `/nix/store/r9msqbfla83v588lxzsmlf30n0br6sld-quetzal-0.1.0`.
  Source and executable hashes are in `sha256.txt`.
- Packaged `serve` with the existing database argument naming a fresh sled child
  creates that store, starts its listener and shuts down cleanly on stdin EOF.
  Restart through the parent wallet directory, with unsupported sibling SQLite
  present and no import receipt, also starts/shuts down successfully without
  importing. `fresh-startup.jsonl`, `reuse-startup.jsonl`.
- With an absent sled child and sibling wallet SQLite, packaged startup selects
  migration. An intentionally unavailable node causes exit 1 before API startup,
  leaves the source bytes unchanged and creates no empty sled. `failed-import.log`
  and `packaged-startup.json`.

The first test compilation caught an unqualified type name in new test code;
it was corrected before the successful checks above. The initial smoke harness
lacked `cmp`; running the same comparison via pinned Nix diffutils confirmed the
source bytes were unchanged.

This correction is covered by path-selection, reuse and failure tests plus the
existing converter's native-fixture checks. It is not a new full live-node import
qualification or independent conformance run. The personal Daedalus directory
shown by the user is unavailable in this environment and was not modified.
