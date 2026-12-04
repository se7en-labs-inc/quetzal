# Implementation plan

Extend the existing Rust migration library and validated typed import boundary;
keep sled as the only live storage and the SQLite reader confined to copied
source snapshots. No runtime architecture or CLI flag change is needed.

Research gate: obtain the exact fork revision, compare versioned SQL migrations
and field serializers with the pinned schema-5 source, then document explicit
version profiles and fixture construction before implementing compatibility.
The GitHub CLI is restricted to Quetzal. The user authorized public source access
and explicitly directed use of agentic-nix Git ingestion. Its current tool supports
whole Git repositories; the attempted fork ingestion failed in the embedding
backend. Read the pinned public source using the user's existing authorization.

Research is complete for the user-specified integration tag, peeled commit
`d884985e1e756d23c7b087ea4dcf6c82bf5085c5`; see `research.md` for sources and
the ingestion backend failure. Implement allocation-mode preservation and typed
durable envelope/claim provenance alongside the existing migration floor. Apply
claims to available balances/spend selection and prevent automatic rebroadcast
of imported durable envelopes. Keep new schemas explicit and retain schema 5.

The initial inventory found that `source::version` rejected every version except
5 and import receipts in `lib.rs` hard-coded 5. The converter consumes wallet,
credential/discovery, checkpoint, delta-UTxO, history/CBOR, submission and delegation
tables. Each affected representation needs evidence-backed conversion tests.

Preserve the constitution's financial correctness, encrypted secrets, Nix builds,
era-aware types, API compatibility and exclusive sled destination. No automatic
commit, push, personal import or unrelated worktree changes.
