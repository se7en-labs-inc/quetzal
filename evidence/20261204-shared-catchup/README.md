# Shared catch-up, 2026-12-04

Candidate worktree: `/home/sam/work/se7en/quetzal/008-shared-catchup`, based on
master `4523504`. This receipt accompanies the implementation commit. See
`specs/008-shared-catchup/`.

## Supplied cold-start baseline

The user launched a Nix-built backend through a Daedalus CLI test tool, with a
Mithril-bootstrapped Preview node and one wallet restored from a mnemonic.
The exact old executable/derivation is not established by the log. No mnemonic,
wallet identifier or full HTTP log is retained here.

Backend startup: 06:06:43.910582 UTC; shutdown: 06:22:14.168090 UTC. This is
approximately 930.26 seconds of process lifetime, not a precisely observed
wallet-ready duration. The user poll at 798 seconds showed 87.34% progress and
wallet height 4,323,917. Their samples imply approximately 5,418 wallet blocks/sec
overall and 6,031 blocks/sec between 525 and 798 seconds.

Shutdown counters: 4,925,729 wallet applications, 4,925,729 pool applications,
9,851,456 decoded blocks and 29,721,062,044 received bytes. Historical progress
reports consistently show two queued catch-up groups and no live consumers.
These counts establish duplicate historical fetching/decoding. They do not
attribute CPU time to decoding, pool writes or wallet matching.

`baseline-counters.json` contains selected timestamps and aggregate counters.
Original user-provided log SHA-256:
`1f12e2ae2b7c848399b11e636a124d5e074cea2f788ccfad04a67186cb102b4b`.

## Candidate behavior and deterministic checks

At dispatch, nearby suspended cohorts merge within 64 consumers and a 16,384
block-height range. Each consumer keeps its own cursor. Ahead native points
are validated; already-applied blocks are skipped for that consumer. Unknown
restored pool heights cannot be treated as origin. Distant and conflicting
cohorts retain separate turns. No threads, storage formats or API flags added.

Seven sync tests pass, covering range/capacity bounds, queue order/removal,
unknown heights and conflicting points, initial intersection handling, an early
wallet receipt with an ahead pool consumer, pool counts, rollback/reopen and
stale ahead-point recovery. The actual coordinator test registers a wallet after
the pool stream starts. Both consumers process 8,192 blocks; decoded count is
12,287 (4,095 initial pool blocks plus the wallet's one full traversal). The
remaining tail is shared. This is a deterministic protocol receipt, not a native
wall-time benchmark.

An initial additional test fixture failed because its mock node subtracted one
from the offered zero slot. The fixture lookup now handles zero explicitly;
no scheduler design change or deadline relaxation was made.

## Qualification status

Formatting and strict workspace/all-target/all-feature Clippy passed. The first
full workspace run passed API sync/unit checks and benchmark fixture tests but
two existing subprocess HTTP tests timed out at their three-second wallet-create
deadline while the Nix release build was running. The failing log is preserved
as `workspace-tests.log`. The quiet unchanged rerun passed both subprocess tests
but hit a sled reopen lock in the existing migration test
`imported_modes_select_the_expected_payment_change_after_reopen`; see
`workspace-tests-quiet.log`. No migration code, HTTP test deadlines or scheduler
design was changed in response. The final unchanged rerun is recorded in
`workspace-tests-final.log`.

The final unchanged workspace/all-feature run passed **157 tests, zero failed,
four explicitly ignored external-fixture tests**, including the previously
failing process and migration cases. No external native fixtures were supplied.

Nix package build and its release test phase passed (152 passed, 4 external-fixture
tests ignored), including the scheduler and process shutdown tests. The packaged
`cardano-wallet --help` passed. Candidate package:
`/nix/store/cyg4i8lgsqd6qai3dffbh0inaky2fhhc-quetzal-0.1.0`.
Executable SHA-256:
`a04fb7f283ab26ae106a0750407a76a4c339f97518b3aa8aa27832aef0a24925`.
Source and lock identities are recorded in `source.sha256`; package checks and
binary identities are in `package-tests.log` and `package-binaries.sha256`.

No native candidate cold-start rerun, measured speedup, full feature-005 runtime
qualification or unchanged external conformance run is established here.
