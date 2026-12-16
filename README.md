# Changegraph

**A correction-aware search engine for software history.** Connect a repository, chat with everything that ever happened to it — commits, deploys, CI outcomes, errors — and when any fact turns out wrong, correct it and watch every dependent answer rederive itself. Nothing is ever erased; the correction becomes part of the history too.

Live demo: **https://changegraph.onrender.com**

## Why

Every mainstream search/memory system embeds text into vectors. The moment text becomes a vector, *which facts live inside it* is destroyed — so when one fact changes, no vector system can tell you which of its answers depended on that fact, at any price. Its only repair is re-embedding everything and hoping.

Changegraph never destroys that structure. Facts are extracted as assertions in a graph, and every assertion carries its **receipt** — the exact evidence it came from. Retract one fact and the dependents recompute deterministically. They *correlate*; this *derives*.

See [VISION.md](VISION.md) for the full thesis and market analysis.

## What you can do

- **Paste any GitHub repo** — the graph builds live from its real commit history.
- **Chat with the history** — "which files did these commits touch?" — answers composed over verified graph rows, every citation carrying its receipt: the commit quote, provenance, observed timestamp, and a link back to the source.
- **Correct a fact** — open any receipt, exclude the link, and watch every answer that depended on it rederive itself — with a full accounting of what changed, what survived, and an undo. Nothing is deleted.
- **Honest absence** — ask something the evidence can't support and it says so, instead of inventing an answer.

## Architecture

Rust workspace — server-side ingestion, with the engine compiled to WebAssembly so the browser can hold and query the graph client-side.

| Crate | Role |
|---|---|
| `crates/core` | the correction-aware fact graph: assert / retract / restore — retraction never deletes |
| `crates/ingest-git` | walks any git repo's history → typed facts with commit-message receipts |
| `crates/ingest-github` | CI workflow runs and deploy events → facts |
| `crates/ingest-sentry` | error events → `ErrorFirstSeen` facts linked to releases |
| `crates/api` | axum service: ingestion, queries, retraction endpoints |
| `crates/wasm` | the engine compiled for the browser |

Fact kinds: `CommitTouches`, `DeployShips`, `CiOutcome`, `ErrorFirstSeen`, `ServiceDependsOn`, `ExternalIncident` — each with `Receipt { source, quote, start_offset, end_offset }`.

## Honesty discipline

No claim without a receipt. Inferred relationships are labeled inferred. Absence of support is never presented as a negative claim about the world. Retraction never deletes.

## License

MIT OR Apache-2.0
