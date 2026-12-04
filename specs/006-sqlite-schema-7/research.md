# Pinned format research

The user identified `integration/20261030-2`. Its annotated tag object is
`d1f8e48e3fff83d9e6003575979bcf5571344a00`; the peeled source commit is
`d884985e1e756d23c7b087ea4dcf6c82bf5085c5` in se7en-labs-inc/cardano-wallet.
`Migration/New.hs` ends at version 7. The fork's master ends at 5 and is not the
correct source. A separate multi-account branch uses a different version-6
format; numeric version alone must not authorize that layout.

Agentic-nix Git ingestion resolved master to b96652a6cc87 but failed during
indexing: Ollama HTTP 500, model load failed/NullResult after five retries.
The user authorized public-source inspection. Exact source files at the pinned
integration commit were retrieved through public raw GitHub. Existing upstream
and Pallas source can still be retrieved through agentic-nix without embeddings.

## Source anchors

Paths relative to the pinned GitHub source:

- `lib/wallet/src/Cardano/Wallet/DB/Sqlite/Migration/New.hs`: migration chain 2–7.
- `lib/wallet/src/Cardano/Wallet/DB/Store/Submissions/Migrations/V6/Migration.hs`:
  adds durable dApp envelopes and normal/collateral claims; copies original
  signed bytes; maps old 0/1/2 states to 4/5/6 and starts them unauthorized.
  The old submissions table remains, and cannot override newer durable state.
- `lib/wallet/src/Cardano/Wallet/DB/Store/Checkpoints/Migration.hs`: 6–7 changes
  the normal Shelley account's allocation mode to `single_receiving`.
- `lib/address-derivation-discovery/lib/Cardano/Wallet/Address/Discovery/Sequential.hs`:
  single receiving uses external index 0, single change uses internal index 0,
  increasing allocates internal addresses. Historical discovery remains intact.
- `lib/wallet/src/Cardano/Wallet/DB/Sqlite/{Schema,Types}.hs`: exact new columns,
  status enumeration 0–6, input roles 0/1 and `single_receiving` serialization.
- `lib/wallet/src/Cardano/Wallet.hs`: durable authorization/broadcast/reconciliation;
  imported evidence is not a fresh broadcast authorization.

## Mapping plan

Accept the verified 5 and 7 profiles; require the version-7 durable tables. Keep
unknown versions unsupported. Store allocation mode with account-key metadata
without changing existing wallet record encoding. Apply it in payment and balance
change-address selection. Keep all historical address pools and allocations.

Preserve durable envelope metadata and claims in the existing migration journal,
with typed records validated against signed transaction hashes and actual normal/
collateral inputs. Keep legacy signed provenance, but durable state is authoritative
for active claims. Only pending history receives ordinary pending projections;
unbroadcast envelopes must not invent transaction history. Retain claims until
confirmation/expiry/explicit forgetting and exclude them from spend selection.
Block automatic retry for imported durable envelopes; importing cannot grant a
new broadcast authorization. Ordinary schema-5 retry behavior remains unchanged.

Build schema-7 test databases from private snapshots of retained owned schema-5
fixtures by applying the actual new tables/data transformations and mode update.
Assert exact persisted bytes/fields, source immutability, balance/reservations,
change destinations, reopen behavior and negative identities/claims/versions.
This is not merely a version-number relabel.
