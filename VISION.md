# Changegraph — Full Context Document for a Zero-Context Agent

> Read this top to bottom and you know everything: what was built, why it wins, what we're building next, and exactly how. No other context required.

---

## PART 0 — The one idea everything hangs on

**Vector RAG structurally destroys the information that correction requires.**

Every mainstream AI memory/search system works the same way: text is embedded into vectors, and retrieval is geometric proximity. This is fast and useful — but the moment text becomes a vector, *which facts live inside it* is destroyed. A vector is a point in space; it has no parts. Therefore:

- When one fact in the world changes or turns out wrong, a vector system **cannot tell you which of its answers depended on that fact** — not inefficiently, but *at any price*, because the dependency structure was never stored.
- Its only repair is re-embedding everything and hoping — it can never say what broke, what survived, or why.
- It cannot show you the exact evidence for a claim because the claim's connection to its evidence is gone.

**The correction-aware alternative** (what we built): text is read and facts are extracted *as assertions in a graph, and every assertion carries its receipt* — the exact passage it came from, with exact character offsets. Because the dependency structure exists, retracting one fact recomputes exactly which answers depended on it. Deterministically. No re-embedding, no prayer. Nothing in the market does this — not incident.io, not FireHydrant, not Sourcegraph, not Greptile, not Datadog. They all *correlate*; we *derive*.

That thesis was proven in a working product (Witness) and validated on a public benchmark under hostile audit. Now it becomes a search engine over software change itself: **Changegraph**.

---

## PART 1 — What Witness is (the finished, deployed, benchmarked product)

**Witness** is a correction-aware memory/graph layer built on **HydraDB** (a temporal graph database), created for the HydraDB "Prove It" hackathon (submission December 15, 2025). Open source: `github.com/GC-WORK11/witness`. Live deployment: `witness-demo.onrender.com`.

### What it does

A visitor pastes plain text (e.g. two film write-ups). Witness does not embed it — it extracts typed facts (`DIRECTED`, `APPEARED_IN`, `WROTE`) as graph edges, each carrying its receipt: the exact source passage with character offsets, labeled `visitor-supplied` or catalog provenance. Then:

- **Connection queries**: pick two people, and answers travel through the graph — "Inception connects them — Leonardo DiCaprio appears in it, Christopher Nolan directed it" — every step with receipts.
- **The correction moment (the entire product thesis in one interaction)**: tap any extracted credit to retract exactly that one assertion. The struck edge physically vanishes from the constellation, the answer rederives itself live — honest-empty when support disappears, previously-excluded answers surfacing when exclusions lift — and the engine reports the computed impact with the decisive assertion's exact id. Tap again: exact undo. Nothing else is touched.
- **Honest absence**: when nothing supports an answer, it says so — absence-of-support in the provided text, never a fabricated answer, and never confused with a negative claim about the world.

### The surfaces (all live)

| Surface | URL | What it is |
|---|---|---|
| Paper/editorial site | `witness-demo.onrender.com/` | Journal-styled showcase: honest benchmark table, mechanism story, how-to-use cards |
| Correction playground | `witness-demo.onrender.com/playground.html` | The interactive game-feel demo described above — floating receipt cards, constellation, retract/undo |
| Recut | `witness-demo.onrender.com/app.html#recut` | Consumer product on the same engine: movie-night-for-two picker with structured dropdowns of 187 era-spanning curated films, cascading refinement, live Wikipedia ingestion for out-of-catalog titles |
| First Call | `witness-demo.onrender.com/app.html#firstcall` | Second consumer surface (clinical-trials-flavored track) |

All surfaces share one design system (paper/ink/teal/amber tokens) and every number shown is scoped to what was actually measured. Full regression: 37/37 PASS against live deployed bytes, run hostile by an independent verification lane.

### The benchmark (the part judges care about)

Public benchmark: **HotpotQA** — real documents, gold answers, official test split sealed. Same text, same neural cross-encoder reranker for both sides. Headline verified numbers (nDCG@10 / recall@10):

| System | nDCG@10 | recall@10 |
|---|---|---|
| dense vector RAG + CE (strongest vector baseline) | 0.8227 | 0.8168 |
| Witness lexsynth graph + coverage insertion + CE | 0.8539 | 0.8595 |
| trivial-bigram channel + insertion + CE (strongest measured cell) | 0.8583 | 0.8672 |

- Margin over dense+CE: **+3.1 nDCG / +4.3 recall, statistically significant** (clustered paired bootstrap, thousands of queries).
- **Cost**: insertion is 0.208 ms/query (independently corroborated at 0.171ms); the honest cost is corpus-scale memory (778.7MB serialized graph, ~8.11GB RSS with the mandatory lowercased corpus dictionary). Published, not hidden.
- **Honest negatives, published deliberately**: (a) MuSiQue transfer is negative vs the strongest hybrid — we publish that; (b) PPR reweighting — the mechanism we originally hypothesized — is *refuted* by a trivial-lexical-overlap control at both first-stage and cascade level; what survives every control is **coverage insertion via the mention graph** (sparse missing-bridge repair: 155 improved vs 23 worsened queries). This negative+positive honesty is a deliberate hostile-judge strategy.
- **Reproducibility**: `make eval` reruns the frozen core; `make eval-controlled-artifacts` independently re-verifies all 12 published comparator artifacts from shipped bytes (sha256 inventories + CUSTODY.md; fresh-clone verification exits 0; independent rescoring reproduces exact metrics and significance).

### How Witness is built (sketch)

- HydraDB temporal graph as substrate (valid-time edges; retraction = edge invalidation, never deletion).
- Extraction adapters (films/credits, trials) producing typed facts + receipts.
- Fusion retrieval for benchmark arms: 75% dense+BM25 backbone + graph channels + mention-graph coverage insertion + neural cross-encoder cascade — every composition publicly disclosed, no "zero neural" overclaims.
- Render.com Docker deployment, manual deploy triggers, zero-downtime swaps.

---

## PART 2 — What the market does and doesn't do (the analysis that justifies Changegraph)

Scanned December 15, 2025:

**Incident/change-analysis incumbents:**
- **incident.io** — AI SRE assistant: "identifies the likely code change behind the incident, suggests fixes, can open PRs." Closest rival. But: probabilistic correlation, enterprise-only, no receipts-on-every-claim, no public search UX, no retraction semantics. When its guess is wrong, nothing recomputes — a human just disagrees.
- **FireHydrant** — ingests deploy/infra change events for incident correlation, service catalog, AI summaries. Again: correlation, not derivation. $25/responder/month.
- **Datadog/PagerDuty/Blameless** — same correlation game, bigger sales teams.

**Code search/chat incumbents:**
- **Sourcegraph** — exhaustive structural/semantic code search across every repo and revision, commit/diff/blame history, MCP server for agents. But: zero temporal causality — it can find code, never answer "what broke when we did X."
- **Greptile / Graphify / Augment** — semantic codebase graphs for review and agent context. Same gap: no change-causality, no correction semantics.

**The whitespace (exactly what we occupy):**
1. **Causal, not correlated**: answers derived from a dependency graph over change streams — commits → CI outcomes → deploys → error events → external incidents — every step carrying receipts.
2. **Correction-aware**: when any fact turns out wrong (a misattributed deploy, a bad log line, a mis-parsed changelog), retract it and every affected answer rederives exactly. Nothing in the market does this at all.
3. **A public, playful search-engine UX** — connect any repo, watch the graph build, chat with it. Not an enterprise sales motion; a product you can touch in 30 seconds. ("One of its kind, gen browser search engine" — Govinda's framing.)

---

## PART 3 — Changegraph: the product we're building now

**One-liner**: a search engine for "what broke when we did this" — connect any repository or live project, and it builds a correction-aware graph over everything that changes: commits, PRs, CI/CD runs, deploys, Sentry errors, dependency status pages, release notes. Then you chat with the changelog: *what broke the payments service on Tuesday? what shipped in the release that broke it? if that attribution is wrong, what else could it be?* — and every answer carries receipts.

### User experience target (the demo script writes itself)

1. Paste a GitHub repo URL → graph builds live, constellation of services/commits/deploys blooming (same game-feel DNA as the witness playground — instant, juicy, playable).
2. Chat window: "what broke when we deployed v2.14?" → causal chain with receipts: commit abc → CI green → deploy to prod 14:02 → Sentry error spike first-seen 14:19 in release v2.14 → payments depends on auth, auth was touched in abc.
3. Correction moment: "that deploy attribution is wrong" → retract → watch every dependent answer rederive. The thing nothing else on earth does.
4. Firecrawl layer: the public web side — status pages, incident reports, release notes of the external services you depend on — ingested as facts with the same receipt discipline.

### Technical architecture (Rust core — scaffold EXISTS and compiles)

Repo: `~/repos/changegraph` (Rust workspace, rustc 1.99). Crates:

| Crate | Role | State |
|---|---|---|
| `changegraph-core` | the correction-aware fact graph: `Fact` (typed kind + `Receipt` + timestamp + live flag), `ChangeGraph` with `assert/retract/restore` — retraction never deletes, history is never erased | written, unit-tested |
| `changegraph-ingest-git` | walks any local git repo's history → `CommitTouches` facts per component with commit-message receipts | written, unit-tested |
| `changegraph-ingest-github` | CI workflow runs → `CiOutcome` facts; webhooks/REST | translator written |
| `changegraph-ingest-sentry` | error events → `ErrorFirstSeen` facts linked to releases | translator written |
| `changegraph-api` | axum service on :7676 — fact listing now; the dependency query + retract endpoints next | boots |
| `changegraph` (cli) | `changegraph ingest <repo>` — point at any repo, get the graph | written |

Fact kinds in the core model: `CommitTouches`, `DeployShips`, `CiOutcome`, `ErrorFirstSeen`, `ServiceDependsOn`, `ExternalIncident` — each with a `Receipt { source, quote, start_offset, end_offset }`.

### Tech stack mandate (Govinda's directive for the SOTA-agent handoff)

- **Rust** — all core engine work: ingestion, graph, query evaluation. Memory safety + performance are non-negotiable at change-stream scale.
- **WebAssembly** — the graph engine compiles to wasm so the *browser itself* can hold and query the graph client-side: instant, playful, zero-latency correction interactions — the same game-feel DNA as the witness playground. Server-side Rust for ingestion, wasm for the interactive edge.
- **GitHub OAuth (GitHub App)** — the connect-your-repo flow: user authorizes, we ingest. Never personal-access-token-in-a-textbox UX.
- **Sentry + realtime APIs** — webhook-first ingestion everywhere; polling is the fallback, never the primary path.
- **Deployment framework** — the product must be deployable as a hosted service with per-customer graph isolation; reference implementation targets container deploys (Render/Fly) with the wasm client served statically.

### Ingestion design (how it gets the logs — Govinda's exact question)

- **GitHub**: OAuth/GitHub App → REST poller (commits, PRs, releases, workflow runs) + webhook receiver for realtime. CI/CD outcomes come from workflow-run conclusions; deploy facts from deployment events/release events.
- **Sentry**: auth token → events/issues API, keyed by release → `ErrorFirstSeen` facts linking error fingerprints to the release that introduced them. Any other error tracker (Bugsnag/Rollbar) is the same shape behind a connector trait.
- **Generic CI/CD**: anything that can POST a webhook (GitLab CI, CircleCI, Jenkins, Vercel, Render deploy hooks) → normalized `CiOutcome`/`DeployShips` facts. Render/Vercel deploy hooks are the reference implementation because we run on them.
- **Firecrawl**: scheduled crawl of dependency status pages / changelogs / release notes → `ExternalIncident` and release facts with exact quotes as receipts. (Firecrawl API key needed from Govinda — free tier exists.)
- **Service dependency graph**: declared (parsed from docker-compose/k8s manifests/helm charts) + observed (error propagation correlation as a *hint*, clearly labeled inferred-not-receipted — the honesty discipline from witness applies everywhere).

### Honesty discipline (non-negotiable, inherited from witness)

- No claim without a receipt. No fabricated edges. Inferred relationships are labeled inferred.
- Absence-of-support ≠ negative claims about the world.
- Every latency/cost number shown must be measured. Benchmarks publish negatives.
- Retraction never deletes — the correction itself is part of history.

### Roadmap (order of execution)

1. **Walking skeleton**: CLI ingest of a real repo → api serves the graph → minimal web constellation + chat → retract/undo. (Days, not weeks.)
2. **GitHub connector live** against a real active repo (use witness itself as the first demo corpus — its own dramatic change history is the perfect demo data).
3. **Chat layer** — LLM over the graph with tool-use constrained to receipted facts (Claude — $100 credits already secured).
4. **Sentry + generic webhooks + firecrawl**.
5. **Public hosted version** — connect-your-repo onboarding, playful constellation UX.

---

## PART 4 — Operational state right now (December 15, 2025)

- Witness submission: repo public, deployed live, launch video (v11) finished, benchmark custody verified. The walkthrough video is in final production (voice recording + composite pipeline validated end-to-end).
- Witness benchmark hardware: NVIDIA Tesla T4 available for any re-burns.
- Claude API credits: $100 secured (API key in hand) — for the chat layer.
- Build machine: Rust 1.99 toolchain ready; the changegraph workspace compiles and its core/git tests pass.
- Team topology: multiple coordinated Devin lanes (verification, benchmark, design) ran the witness launch; the same pattern applies here — one hostile-verification habit is mandatory, because the entire brand is *receipts*.
