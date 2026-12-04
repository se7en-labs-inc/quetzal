# Import schema-7 wallets from the se7en-labs-inc fork

## Problem and user story

Automatic startup correctly discovers the SQLite wallet beside the missing sled
directory, but rejects its reported schema version 7. The user runs the
`se7en-labs-inc/cardano-wallet` fork. Existing qualification only covers schema 5
from upstream revision `2fc5c383`.

As a user replacing that fork, start Quetzal using the unchanged launcher and
receive the complete existing wallet state without a new migration flag.

## Requirements

- FR001 Pin and inspect the fork's actual schema-6 and schema-7 migrations and
  serialization before changing accepted versions. Record source identities.
- FR002 Preserve encrypted credentials, wallet identities/families, discovery,
  UTxOs/assets, history, local submissions, staking state and checkpoints under
  the verified schema-7 representation. Explicitly reject unsupported semantics.
- FR003 Preserve existing schema-5 support and unknown-version rejection. Never
  treat merely changing a version number on a schema-5 fixture as qualification.
- FR004 Share profiles across standalone inspection/check/import and automatic
  startup. Receipts must report the actual source schema, not a hard-coded 5.
- FR005 Retain absent-sled-only discovery, no new flag, read-only source snapshots,
  WAL handling, no-replace publication and failure before API startup.
- FR006 Test concrete schema changes, negative malformed/future layouts and
  legacy regression. Record native-fixture and live-node verification separately.

## Acceptance

An owned stopped schema-7 SQLite fixture with the fork's actual layout converts
and reopens with independently checked state and credentials. Schema-5 fixtures
remain valid; unknown versions and unsupported state produce no published store.
Formatting, strict Clippy, workspace tests and Nix packaging pass. A personal
database is not imported or rewritten as a test.
