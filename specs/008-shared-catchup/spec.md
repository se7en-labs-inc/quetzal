# Feature Specification: Share nearby historical replay

**Feature Branch**: `008-shared-catchup`
**Created**: 2026-12-04
**Status**: Implemented and locally validated; native timing rerun pending
**Input**: Improve Preview genesis restoration when pool history and one wallet compete on the synchronization thread.

## User Scenarios & Testing

### User Story 1 — Restore a wallet alongside pool history (P1)

A fresh service starts pool following before the CLI restores its wallet. Nearby
historical consumers should share the remaining fetch/decode work even when they
miss the initial registration window.

**Independent test**: Queue an already-started pool consumer ahead of a new
wallet, select a merged cohort and replay a scripted node chain. Both cursors
reach the tip, with one decode per supplied block and no duplicate pool effects.

**Acceptance scenarios**:
1. Given nearby started/new cohorts, when a replay turn ends, then they can share
   their next stream without skipping the older wallet's history.
2. Given an ahead consumer, when replay starts earlier, then its native point is
   validated before already-applied history is skipped.

### User Story 2 — Preserve fairness and recovery (P1)

**Independent test**: Exercise distant cursors, unknown heights, conflicting
points, full cohorts, removal, multiple queued groups, restart and rollback.

**Acceptance scenarios**:
1. Given distant histories, when scheduling runs, then they keep fair separate
   turns rather than repeatedly replaying a large earlier range together.
2. Given a removed consumer, when selecting a cohort, then it is excluded.
3. Given a stale ahead point, when native validation fails, then that consumer
   resets through the existing recovery path rather than skipping history.

## Requirements

- **FR-001**: Merge nearby queued historical cohorts at completed-turn boundaries,
  including pool/wallet consumers registered at different times.
- **FR-002**: Preserve each cursor, atomic block effects, native intersection
  validation, rollback, namespace isolation and removal acknowledgments.
- **FR-003**: Bound consumers and the additional already-covered history traversed
  when merging. Do not merge live following into historical replay.
- **FR-004**: Preserve FIFO order for cohorts not merged; distant work keeps turns.
- **FR-005**: Expose pool application counts in progress logs so duplicate replay
  can be distinguished from shared replay during a native trial.
- **FR-006**: Keep existing API, CLI, storage formats and runtime thread limits.

## Success Criteria

- **SC-001**: A deterministic delayed-registration pool/wallet trial processes the
  shared historical tail with one decode per block; pool counts and both final
  cursors match independent expected results, including reopen/rollback.
- **SC-002**: Tests establish capacity, range, queue order and cancellation bounds.
- **SC-003**: Workspace tests, formatting, strict all-target/all-feature Clippy
  and Nix packaging pass. Native wall-time improvement is reported only after a
  comparable rerun; the old late-watch diagnostic is not a cold-start baseline.

## Assumptions and Scope

The provided 2026-12-04 cold-start log establishes duplicate replay, not a CPU
profile. This feature addresses that duplication within existing feature 005's
architecture. Dedicated storage writers, pending-expiry caching, prefetch,
unbounded historical indexes and full feature-005 qualification remain separate.
