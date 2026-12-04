# Tasks

- [x] T001 Pin fork revision and inspect schema-6/7 SQL and serializers; complete
      research and concrete mapping/test plan before changing accepted versions.
- [x] T002 Implement verified schema profiles and any required conversions in
      `crates/quetzal-migrate/src/source.rs` and `convert.rs`.
- [x] T003 Report actual schema version in import receipts and update CLI/docs.
- [x] T004 Add fixtures reflecting real schema changes, independently assert
      imported state/credentials and retain schema-5/future-version/failure tests.
- [x] T005 Run formatting, strict Clippy, workspace tests, owned native fixture
      checks and Nix build; retain exact source identities and verification scope.
- [x] T006 Preserve allocation mode in imported storage and payment/balancing
      change selection, retaining legacy/default decoding behavior.
- [x] T007 Persist typed durable envelopes/claims, prevent imported automatic
      retries and preserve reservation/expiry/confirmation/forgetting behavior.

Source research and implementation are complete for integration/20261030-2,
commit d884985e1e756d23c7b087ea4dcf6c82bf5085c5. Native verification applies
the actual V6/V7 transformations to snapshots from the owned five-family fixture;
it is not a fresh live session with the integration fork or the user's database.
