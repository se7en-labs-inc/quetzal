# Implementation Plan: Share nearby historical replay

**Branch**: `008-shared-catchup` | **Date**: 2026-12-04 | **Spec**: [spec.md](spec.md)

## Summary and Research

The supplied `../cardano-wallet.log` records 4,925,729 wallet and 4,925,729 pool
applications, 9,851,456 decoded blocks and 29,721,062,044 received bytes. Two
catch-up groups persist throughout restoration. The first reported cursor gap
is approximately 8,190 blocks. Started cohorts currently never merge. Creating
more threads alone would retain duplicate fetching/decoding and pool writes.

Extend scheduling inside `crates/quetzal-api/src/shared_sync.rs`. At dispatch,
choose the first nonempty queued cohort, then absorb compatible queued cohorts
without changing the order of the remaining queue. Preserve the existing
single active catch-up and independent live stream. Merge only groups whose
combined cursor range is at most four 4,096-event quanta (16,384 block heights)
and whose combined membership is at most 64. This bounds extra historical replay
while covering the observed initial separation. Reject conflicting hashes at the
same slot. Unknown non-origin heights may merge only at the same native point;
never interpret a restored pool checkpoint's zero height as genesis.

Existing `follow` selects the oldest cursor and validates ahead points before
skipping their history. Merging never advances any cursor or writes storage.
Pool and wallet application stay in the existing ordered block loop. Existing
atomic effects, empty checkpoints, reversible pool batches, cancellation and
shutdown behavior stay in force. Add `pool_blocks` to progress reports.

## Technical Context

Rust 2021, pinned project Nix/Fenix toolchain, Tokio/Pallas/sled already present;
no new dependencies or storage schema. Scheduler selection uses bounded vectors
of existing `Arc<Member>` handles; no retained block cache or new tasks/threads.
Tests use the actual Pallas Unix-socket protocol with deterministic fixture
blocks and real sled stores, plus scheduler boundary tests.

## Constitution Check

Safety: independent cursors, native validation and reversible storage retained.
Era support: unchanged multi-era traversal. Types: existing Checkpoint/Member,
propagated lock errors; no production unwrap/expect. API/TLS unchanged. Nix
development and packaging required. Sled remains sole live storage. Domain
and protocol integration tests plus strict formatting/Clippy gates required.
No new constitution exceptions; feature 005's unfinished wider isolation work
is not claimed complete. Post-design check: these gates still hold.

## Validation and Delivery

1. Test FIFO selection, range/capacity boundaries, unknown heights, conflicting
   forks and removed members.
2. Reproduce delayed pool/wallet cohorts with a scripted node; verify shared
   decode counts, independent cursor coverage, durable pool counts and rollback.
3. Run workspace/all-feature tests, formatting, strict all-target/all-feature
   Clippy, and `nix build --no-link --print-out-paths`.
4. Update `docs/shared-sync.md` and feature 005's progress notes. Record a
   privacy-minimized baseline receipt and validation results, without copying
   mnemonic, wallet identity, request payloads or the full supplied log.
5. Provide the candidate package for the user's existing Daedalus CLI cold-start
   rerun. Do not claim measured native acceleration before that rerun exists.
