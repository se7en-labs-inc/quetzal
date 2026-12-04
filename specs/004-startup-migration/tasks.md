# Tasks

- [x] T001 Extract shared conversion/import library preserving standalone CLI.
- [x] T002 [US1] Implement startup layout discovery and atomic managed import.
- [x] T003 [US1] Integrate before API binding/workers; log startup migration phases.
- [x] T004 [US2] Test fresh/direct/SQLite/managed layouts, failed import, restart,
      interrupted/concurrent publication and invalid managed destination behavior.
- [x] T005 Document automatic startup and retained explicit migration tooling.
- [x] T006 Run formatting, workspace tests, strict all-target Clippy and Nix build.
- [x] T007 Exercise real serve startup against native funded SQLite fixtures,
      verify all families and restart, and retain public evidence in Quetzal.

## Startup discovery correction — 2026-11-19

- [x] T008 Normalize wallet-state and `quetzal.sled` argument forms; discover
      sibling wallet SQLite files only when sled is absent. Require no new flag.
- [x] T009 Reuse existing valid sled without requiring an import receipt;
      preserve optional receipt validation, incomplete-state failure and no replace.
- [x] T010 Regress both path forms, existing stores with corrupt SQLite,
      backup/pool-only directories, discovery/import failure and source retention.
- [x] T011 Update startup documentation and run Nix migration/workspace checks,
      strict Clippy, formatting and package build. Record native verification scope.
      Evidence: `evidence/20261119-startup-discovery/`. 146 workspace tests pass;
      the explicit owned native SQLite conversion/authentication test passes for
      all five families. Packaged startup/reuse and fail-closed behavior pass.
      No new live-node full migration trial or personal-wallet import is claimed.
