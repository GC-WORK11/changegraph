# Changegraph — Product Vision

> What this is, why it exists, and how it's built.

---

## The one idea everything hangs on

**Vector RAG structurally destroys the information that correction requires.**

Every mainstream AI memory/search system works the same way: text is embedded into vectors, and retrieval is geometric proximity. This is fast and useful — but the moment text becomes a vector, *which facts live inside it* is destroyed. A vector is a point in space; it has no parts. Therefore:

- When one fact in the world changes or turns out wrong, a vector system **cannot tell you which of its answers depended on that fact** — not inefficiently, but *at any price*, because the dependency structure was never stored.
- Its only repair is re-embedding everything and hoping — it can never say what broke, what survived, or why.
- It cannot show you the exact evidence for a claim because the claim's connection to its evidence is gone.

**The correction-aware alternative** (what Changegraph implements): facts are extracted *as assertions in a graph, and every assertion carries its receipt* — the exact evidence it came from. Because the dependency structure exists, retracting one fact recomputes exactly which answers depended on it. Deterministically. No re-embedding, no prayer.

Changegraph applies this to software history itself: a search engine over everything that changes in a project.

---

## What the market does and doesn't do

**Incident/change-analysis incumbents:**
- **incident.io** — AI SRE assistant: identifies the likely code change behind an incident. Closest rival. But: probabilistic correlation, enterprise-only, no receipts-on-every-claim, no retraction semantics. When its guess is wrong, nothing recomputes — a human just disagrees.
- **FireHydrant** — ingests deploy/infra change events for incident correlation. Again: correlation, not derivation.
- **Datadog/PagerDuty/Blameless** — same correlation game, bigger sales teams.

**Code search/chat incumbents:**
- **Sourcegraph** — exhaustive structural/semantic code search, commit/diff/blame history. But: zero temporal causality — it can find code, never answer "what broke when we did X."
- **Greptile / Graphify / Augment** — semantic codebase graphs for review and agent context. Same gap: no change-causality, no correction semantics.

**The whitespace Changegraph occupies:**
1. **Causal, not correlated**: answers derived from a dependency graph over change streams — commits → CI outcomes → deploys → error events — every step carrying receipts.
2. **Correction-aware**: when any fact turns out wrong (a misattributed deploy, a bad log line), retract it and every affected answer rederives exactly. Nothing in the market does this.
3. **A public, playful search-engine UX** — connect any repo, watch the graph build, chat with it. A product you can touch in 30 seconds.

---

## The product

**One-liner**: a search engine for "what broke when we did this" — connect any repository, and it builds a correction-aware graph over everything that changes: commits, PRs, CI runs, deploys, error events. Then you chat with the changelog: *what broke the payments service on Tuesday? what shipped in the release that broke it? if that attribution is wrong, what else could it be?* — and every answer carries receipts.

### The experience

1. Paste a GitHub repo URL → the graph builds live.
2. Chat: "what broke when we deployed v2.14?" → causal chain with receipts: commit → CI green → deploy → error spike first-seen in that release.
3. The correction moment: "that attribution is wrong" → retract → watch every dependent answer rederive. Nothing erased — the correction itself becomes part of history.
4. Honest absence: when the evidence isn't there, it says so instead of inventing an answer.

### Architecture

Rust workspace:

| Crate | Role |
|---|---|
| `changegraph-core` | the correction-aware fact graph: `Fact` (typed kind + `Receipt` + timestamp + live flag), `ChangeGraph` with `assert/retract/restore` — retraction never deletes |
| `changegraph-ingest-git` | walks any git repo's history → `CommitTouches` facts with commit-message receipts |
| `changegraph-ingest-github` | CI workflow runs → `CiOutcome` facts; webhooks/REST |
| `changegraph-ingest-sentry` | error events → `ErrorFirstSeen` facts linked to releases |
| `changegraph-api` | axum service — fact listing, dependency queries, retract endpoints |
| `changegraph-wasm` | the engine compiled to WebAssembly so the browser itself holds and queries the graph client-side: instant, zero-latency correction interactions |

Fact kinds: `CommitTouches`, `DeployShips`, `CiOutcome`, `ErrorFirstSeen`, `ServiceDependsOn`, `ExternalIncident` — each with a `Receipt { source, quote, start_offset, end_offset }`.

### Ingestion design

- **GitHub**: OAuth/GitHub App → REST + webhook receiver for realtime. CI/CD outcomes from workflow-run conclusions; deploy facts from deployment/release events.
- **Sentry**: events/issues API keyed by release → `ErrorFirstSeen` facts linking error fingerprints to the release that introduced them. Other error trackers fit the same connector trait.
- **Generic CI/CD**: anything that can POST a webhook (GitLab CI, CircleCI, Jenkins, Vercel, Render deploy hooks) → normalized `CiOutcome`/`DeployShips` facts.
- **Service dependency graph**: declared (parsed from compose/k8s manifests) + observed (error propagation as a labeled inference, never a receipted claim).

### Honesty discipline (non-negotiable)

- No claim without a receipt. No fabricated edges. Inferred relationships are labeled inferred.
- Absence-of-support is not a negative claim about the world.
- Every latency/cost number shown must be measured.
- Retraction never deletes — the correction itself is part of history.

### Roadmap

1. Walking skeleton: CLI ingest → api serves the graph → web constellation + chat → retract/undo. **Done.**
2. GitHub connector live against real repos. **Done.**
3. Conversational reading experience — editorial prose answers with inline receipt citations. **Done.**
4. Sentry + generic webhooks.
5. Public hosted version — connect-your-repo onboarding.
