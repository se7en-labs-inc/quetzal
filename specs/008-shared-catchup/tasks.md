# Tasks: Share nearby historical replay

Dependencies: T001 → T002 → T003 → T004 → T005. Reuse feature 005's implemented
shared follower; do not restart its completed work or mark its open tasks done.

- [x] T001 Inspect the supplied baseline, current scheduler, constitution and
  feature-005 artifacts; create spec/plan/tasks in `specs/008-shared-catchup/`.
- [x] T002 [US1] Add bounded FIFO-preserving cohort coalescing and pool progress
  counters in `crates/quetzal-api/src/shared_sync.rs`.
- [x] T003 [US2] Add scheduler range/capacity/fork/unknown-height/removal/fairness
  tests in `crates/quetzal-api/src/shared_sync.rs`.
- [x] T004 [US1] Add real-protocol delayed pool/wallet replay tests including
  durable pool counts, rollback/reopen and stale ahead-point recovery in
  `crates/quetzal-api/src/shared_sync.rs`.
- [x] T005 Run workspace tests, fmt, strict Clippy and Nix package checks; update
  `docs/shared-sync.md`, feature-005 notes and feature-008 validation receipts.

Native Daedalus wall-time rerun is a follow-up measurement, not an inferred
acceptance result from protocol tests or the historical watch-only diagnostic.

Validation: final unchanged workspace/all-feature run passed 157 tests with four
explicit external-fixture ignores. Formatting, strict all-target/all-feature
Clippy, Nix package build/tests and packaged help passed. Earlier failed debug
runs and the successful repeat are retained under
`evidence/20261204-shared-catchup/`; neither test deadlines nor unrelated migration
code were changed. No native elapsed-time improvement is claimed.
