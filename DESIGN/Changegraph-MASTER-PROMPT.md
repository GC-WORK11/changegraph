# Changegraph
## Master build prompt · GitHub Actions, Sentry and Stripe

**For the implementing agent** — Start here. This is the product brief, interaction spec, technical contract and release test in one document. Work in the Changegraph repository. Build a working vertical slice, run it on real project history, then improve it against the acceptance tests below. Deliver the product through its normal website entry point. A design presentation alone does not satisfy this brief.

**First question to answer** — “What happened before our first payment?”

A founder connects a GitHub project, its Sentry project and its Stripe account. One search brings up the passing build, the first observed checkout error and the first successful live payment on a single timeline. Each milestone opens its source. Correct a mistaken release attribution and watch the answer change while the original events stay intact.

**Approved visual direction · v2** — Use the merged screen below as the single visual target. The two originals in References supply its layers. This replaces the earlier five-screen exploration. Acorn is an illustrative project.

![Changegraph search with blue grain and ASCII dithering](Changegraph-Search.png)

---

## 1 · Product decisions

| Decision | Build |
| --- | --- |
| Product | Changegraph, a web search and investigation tool for software history. Witness is the predecessor and one public test repository. |
| First customer | A founder or maintainer tracing the journey from a code change to a working checkout. |
| Three sources | GitHub history and Actions, Sentry errors, Stripe payments. A single project context joins them. |
| Opening experience | Go directly to a useful search surface. A visitor can inspect public history before creating an account. |
| Defining interaction | Exclude one supported relationship from a private investigation. Show changed answers, surviving evidence and an exact undo. The GitHub repository is read-only. |
| Design | A soft blue grain wash with a fine ASCII print over it, graphite type, a single matte translucent field and a thin, measured timeline. |
| Technology | React and TypeScript on Vite, Tailwind CSS through PostCSS, shadcn/ui, Rust, Axum and WebAssembly. |
| Scope boundary | Include read-only payment evidence. Defer money movement, generic connectors, crawling, autonomous code changes, billing administration and a browser extension. |

A commit proves a source change. A workflow record proves an outcome for a run. A successful deployment record connects a revision to an environment. Events occurring near one another justify investigation. Claim a production cause only when direct evidence supports that claim. Never turn a red workflow into a customer outage.

### Start in the right workspace

1. Inspect repository instructions, current changes, workspace manifests, lockfiles, tests and existing web assets. The supplied brief describes a Rust workspace at `~/repos/changegraph`. Verify it before relying on it. If only the Witness repository is present, use a separate Changegraph workspace. Preserve the user's edits.
2. Look for `changegraph-core` (facts and correction), `changegraph-ingest-git` (history), `changegraph-ingest-github` (workflow translation), `changegraph-ingest-sentry` (error translation), `changegraph-api` (Axum, reported port 7676) and the `changegraph` CLI. Verify the actual signatures and run the baseline tests. Reuse working code. Add a Stripe adapter following the same contract.
3. First milestone — use the public Git comparison in section 5 to establish real input, receipts and correction. Then implement the combined search below as the primary experience. A GitHub-only build is an intermediate checkpoint.
4. If app installation credentials are unavailable, finish the public read-only path within GitHub's limits and document the exact private-path blocker. Distinguish an unavailable integration from an empty project. Use the project's secure configuration flow for credentials.
5. Stay within the authorized build scope. Keep publication, deployment, paid calls and changes to external repositories under the owner's control.

## 2 · The signature search

**Connected state takes priority.** The first screen for a connected workspace is a luminous, almost empty project search engine. One question, one answer and a short run of source objects. Put connection management behind the project name. Avoid chat bubbles, assistant portraits, sparkle icons, command-line decoration, neon, retro styling, busy sidebars and three separate dashboards.

### Desktop art direction · 1536 × 1024

| Region | Build target |
| --- | --- |
| Header | Changegraph at left, Saved at right. Plain text, no logos or avatar. |
| Texture | Use the supplied blue print to drive the character density described in section 3. Keep plenty of clean white space. |
| Search | Start with a single centered field, 760 px maximum width and 64 px high. Use a simple unfilled arrow. On submit, dock it in the upper area while the texture recedes to a thin band. |
| Scope | Directly underneath, quiet selectors for environment, date range and zone. Each opens a short accessible menu. Show the actual selected scope. |
| Answer | Use one precise figure with its unit for an interval question. Use two or three short lines for a narrative. Keep the selected range visible. |
| Timeline | A graphite hairline with three small points, time labels and concise event names. Set spacing by actual elapsed time. A point opens its evidence. Resolve overlapping labels on demand. |
| Evidence | A quiet “Inspect 3 sources” link. Derive its count from available receipts. Display source names inside the inspector as text. |
| Small screens | 16–18 px input with two-line expansion. Stack events vertically, times beside nodes. Keep actions reachable by thumb. |

Use a single translucent layer to help the question stand out. Keep source detail opaque. Respect reduced transparency. [Apple materials](https://developer.apple.com/design/human-interface-guidelines/materials)

### The launch story · illustrative acceptance case

For the sample Acorn / Checkout project, select Production, December 15, UTC. The example assumes full coverage for that day, one selected CI workflow, one mapped production Sentry project and one mapped live Stripe account. Sample times are exact to the minute here. Use the actual source precision when implementing.

| Time | Milestone | What opens |
| --- | --- | --- |
| 09:00 | CI passed | GitHub Actions workflow, attempt, completion time, head SHA and linked diff |
| 09:12 | First checkout error | Earliest matching Sentry error event, issue, environment, release when present and observed time |
| 09:24 | First payment · $49 | Stripe live success event, amount received, currency, time and redacted payment identifier |

The mockup's short answer is “The first payment came 24 minutes after CI passed.” In production qualify it as “The first payment on Dec 15 came 24 minutes after CI passed.” The second line reads “A checkout error appeared in between.” Never imply the same customer experienced both events. Never imply a successful payment proves the error was fixed.

**Interaction to perfect** — Select “First error”. A white sheet shows its time, Sentry issue and the evidence for its release association. Exclude only that association. Remove the error from the release-specific answer and keep it on the project timeline as an observed event. The 24-minute interval survives. Undo restores the link. Keep this entire journey possible by keyboard.
**Arrive.** One floating field reads “Paste a GitHub repository or comparison”. Below it, “Explore Witness” submits the real public comparison through the normal input path. The secondary action is “Connect private repo”. Returning visitors use “Search project history” and can reopen investigations from Saved.
**Questions to surface only when answerable**

- “What was the first checkout error after this build?”
- “How long between the first checkout error and the first live payment?” In the example, 12 minutes.
- “Which commit was deployed before this error?” Require a successful deployment receipt.
- “Did the same error appear after the first payment?” Show the later observation window.

### First visit and repository investigation

A target interaction sequence, **not measured latency**. Every transition below responds to real data.

**Arrive.** One floating field reads “Paste a GitHub repository or comparison”. Below it, a text link reads “Explore Witness on GitHub”. Selecting it submits a real public comparison through the same path as a pasted URL. The secondary action is “Connect private repo”. Returning visitors see their own recent investigations underneath.

**Recognize.** A valid paste resolves to the repository owner, name and actual default branch or comparison. Give the visitor a chance to change the ref or depth. Pressing Enter opens the history. Keep their input if access fails.

**Discover.** As pages arrive, a thin line draws across the page. Each tick stands for an observed commit. The first useful result is an ordered list of real changes. Enrichment adds pull requests, changed paths, workflow attempts, releases and deployments as available. Show “24 commits loaded · checking workflows” only when those statements are true. Count loaded objects when the total is unknown.

**Ask.** The field now reads “Ask about this history”. Suggest questions derived from actual paths, tags or workflows. A repo without Actions can still answer “Which files changed together?” Enter submits. Shift+Enter inserts a line break. The answer leads with a sentence, followed by the smallest set of evidence paths needed to inspect it.

**Correct.** Select a receipt. A local lens magnifies the exact commit tick, highlights its file and opens the relevant source. Choose “Exclude this link”. The old connection recedes. The affected sentence updates in place, the surviving path stays lit, and a small comparison states exactly what changed. “Undo” remains available in the investigation history after the immediate prompt disappears.

**Return.** Save a question, close the tab and reopen it at the same revision. If new commits arrived, show “Review changes” with the actual count when available. Let the user compare against the saved answer before accepting a new snapshot.

## 3 · Visual direction

Study the generous margin, restrained typography and subtle scope controls of the browser inside Aside’s hero. Build an original search engine around the owner's blue print. The application opens on a question. The reading view opens on an answer. Reserve raw history and event detail for explicit inspection. [Aside](https://aside.com/)

### The signature detail — sky printed in characters

- Start with the pale blue grain from References/01-Aperture.png and lay the dithered characters from References/ASCII-Search.png across it. Both textures are visible at once. Match the merged screen's density, white space and uneven fades. Use spaces, periods, colons, plus signs, asterisks, equals signs and hashes in order of increasing ink.
- At 1536 × 1024, the search field spans roughly x=296–1240 and y=433–529. Keep the controls on their own layer. Feather the ASCII pattern out behind the field and both scope selectors so the grain comes through softly. Text and controls must be real, responsive elements. Scale the crop independently of the type.
- Use IBM Plex Mono at 9–12 px for the print. Aim for individual recognizable glyphs up close and one soft blue shape from a distance. Use one blue ink around #3899D8 at varying coverage on white. Keep navigation, results and questions in graphite sans type.
- Render a static, decorative, non-selectable print with a density-aware crop per viewport. Prefer pre-rendered high-resolution assets at breakpoints. Keep it out of screen readers, keyboard order, search results and copied text. Avoid per-glyph DOM nodes. Show content immediately if art loads late.
- No shine, fake lighting, metallic edging, multicolor accents, provider logos, log feeds, falling code, terminal motifs or idle animation. The pattern has no data meaning. Draw actual evidence on a separate precise rail.
- Carry the same combined texture into the narrow results band. Keep one consistent search layout across the project.

### Frame A · First visit, 1440 × 900

| Area | Geometry and content |
| --- | --- |
| Top edge | 64 px high with 32 px inset. Changegraph at left, Connect GitHub on first visit and Saved after connection at right. |
| Atmosphere | Fine blue characters sit over a grainy blue band. Both soften toward the white upper and lower margins. |
| Center | Place the question near the visual midpoint with generous space on both sides. |
| Composer | 760 px maximum width, 64 px minimum height, radius 32 px. Fine search glyph at left, 17 px input, simple arrow at right. |
| Under field | Show the public example and private access link. Once connected show project and time range. |
| Lower field | Preserve open space. Recent questions live inside Saved. |

### Frame B · Reading a project

At desktop width, center a maximum 1200 px work area. A 56 px top row keeps the repository switcher, revision and sync state in sight. Place an 88 px high history rail immediately under it. Below, allocate a flexible reading column with a 720 px text measure and a 360 px evidence inspector separated by 32 px. Opening a receipt reserves space without covering the selected answer. Close returns focus to its citation. Dock a compact question field at the bottom of the reading column with enough scroll padding for the final result.

The default reading order is **question → answer → evidence → changes**. “History” and “Saved” are sibling views. Use one hierarchy at a time. Keep all navigation in the URL or restorable state, including selected receipt, range, snapshot and scroll position. Back closes the inspector before leaving the investigation.

### Frame C · Small screens

- **1024–1199 px** — two columns when both keep their minimum usable width. Otherwise the receipt opens in a side sheet.
- **768–1023 px** — a single reading column, a horizontally scrollable rail with date boundaries and a sheet for evidence. Preserve the selected event across rotations.
- **320–767 px** — 16 px page insets. Keep the question clear of the keyboard. Use an accessible arrow button. Move ref and range into one scope button. Give the rail a touch scrubber and previous/next controls.
- At **390 × 844**, the selected answer, its leading citation and the change summary should be readable without a horizontal pan. Open receipts as a full-height sheet with a visible close button, diff and bottom action. After exclusion return to the changed paragraph. Respect the keyboard, dynamic viewport and safe area. Only code blocks may scroll horizontally.

### Materials and type

| Token | Light | Dark | Purpose |
| --- | --- | --- | --- |
| Canvas | #F7F9FB | #101316 | Broad field |
| Paper | #FFFFFF | #191D22 | Source and reading surfaces |
| Ink | #16191D | #F2F5F8 | Main prose and actions |
| Muted | #56616F | #AFBAC7 | Dates, refs, secondary text |
| Hairline | #E0E5EB | #333B45 | Passive separators |
| Focus | #174C70 | #B1D8F0 | Selection, focus ring, evidence links |
| Supported | #202429 | #F2F5F8 | Solid stroke and support count |
| Review | #434A52 | #DCE1E6 | Dotted underline and explicit coverage label |
| Removed | #555C64 | #C4C9CF | Strike-through and excluded label |

- **Geist** for the interface, **IBM Plex Mono** for SHAs, timestamps and diff text. Use tabular numbers. Entry title 34/40, question 24/31, answer 17/27, body 15/23, metadata 13/19, source 13/21. Use medium weight for structure. Keep headings tightly spaced and reading text natural.
- **Material** — white at roughly 80% with 12–18 px blur where the question overlaps printed characters. Use a single faint boundary and a flat opaque fallback. No specular reflections or shadow stacks.
- **Form** — 4 px spacing grid, 44 px touch targets, simple line icons. Test interactive boundaries at 3:1 contrast and normal text at 4.5:1 against the actual background.
- **Motion** — press 90 ms, focus 140 ms, receipt 220 ms. On submit move the composer up and crop the existing print into a narrow strip over 280 ms. Anchor surviving answers. Reduced motion swaps states immediately. Announce the result in both modes.

## 4 · Build the history experience

### A project has three useful views

**History** — Initially load the latest 50 commits reachable from the selected head. Label the exact window and expose “Load older” and custom comparison. A commit row shows subject, short SHA, committer time with timezone on demand, changed paths count when known, linked PR and workflow outcome where verified. Expand into a diff with parent selection. “History for this file” narrows the scope and follows verified rename pairs. Unresolved renames are visible gaps.

**Ask** — A single structured answer with follow-up turns below it. Support plain-language requests about changed paths, authorship, which commits touched a path, changes between two refs, first failed run in scope, reruns and what evidence remains after a correction. Resolve ambiguous names or releases in a small chooser. Display the interpreted range and filters as editable controls. Each result can be opened in History.

**Saved** — Each question shows the last answer, pinned scope, last checked time and any pending differences. Select one to see before/after and affected receipts. Keep the original question and its canonical structured query together. “Save as new” forks a question without silently editing other saved questions.

### Make time tangible

- Lay commits out by ancestry. Use dates as annotations. Distinguish compressed gaps and expand clusters on demand. With dense history show grouped counts, then resolve to individual commits at higher zoom.
- Use a translucent range lens with two handles. Dragging previews the proposed range locally. Releasing it requests exact evaluation. Keyboard users can choose both boundaries with a searchable ref picker or step one commit at a time. Offer equivalent list navigation.
- Selecting a commit emphasizes only its known parent, files, associated pull request and workflow attempts. Label edge verbs in the inspector. Keep “occurred later” distinct from “ran on this SHA”.
- Keep the default graph small and anchored. Expand one hop at a time with an explicit “Show 12 more” when necessary. Provide a text path for every visual path. Display an omitted-count marker for any truncated list.
- Stream progress by source. A completed commit scan can coexist with delayed workflow data. Keep available results usable. Show exactly which claims remain unresolved.

### Receipt inspector

The header answers “What does this prove?” Then show the relationship, source object, repository, ref at capture, full immutable SHA or provider object ID, observation time and link to GitHub. Show three lines of context on each side when available. Highlight the precise change with line numbers and textual added/removed markers. Offer “Copy permalink”, “Open on GitHub” and “Exclude this link”.

For a GitHub event, show the exact field and value from the captured source. For a file change, prefer a pinned diff or blob. An unavailable patch supports only the file-level facts actually observed. Treat a commit message as the author's statement. A message saying “fixed outage” alone cannot verify recovery.

### Empty and interrupted states

| Event | Interface response |
| --- | --- |
| Ambiguous username or malformed repository | Keep their text. Show an example in owner/repository form and move focus to the invalid segment. |
| Private or unavailable | “We can’t open this repository with the current access.” Offer GitHub authorization and change repository. |
| Empty repository | “There are no commits on this project yet.” Keep the project switcher visible. |
| No workflows returned | “No workflow runs found in this range.” If permission or coverage is missing show that reason instead. |
| GitHub rate limit | Show last successful snapshot, reset time when known and what will resume. Keep already loaded evidence readable while authorized. |
| New selection during a request | Cancel superseded work where possible. Only the current repository, question, revision and request may update this screen. |
| Question asks what caused an outage | Report what the available runs and deployments establish. State what would be needed to determine cause. |
| Exclusion removes all support | “No remaining evidence for this answer in this investigation.” Keep the excluded source and Undo visible. |
| Sync conflicts with an edit | Keep the investigation pinned, show the newer snapshot, and offer review before reapplying the edit. |

## 5 · Real demonstration and regression oracle

This example uses public GitHub history inspected for this brief. The full comparison and individual file lists were checked. The interactions below are **expected behavior for the new product**. Never embed these outputs in production. The public example may contain the URL and suggested question only.

**Paste this comparison**

https://github.com/GC-WORK11/witness/compare/166195b5e699457f9da2e26cb90bb4cdd985d16a...7eeaa8105699a496eba5cf3b4521a1dbd18ebb71

Use the three reachable commits after the base through the head. For this range the base is an ancestor. Ask **“Which files did these commits touch?”** This means the union of per-commit paths. A net diff can hide edits that were later reversed.

| Commit | Observed paths | Receipt |
| --- | --- | --- |
| 271cc20 | apps/site/index.html | [Site layout change](https://github.com/GC-WORK11/witness/commit/271cc20c672b21c1a80cf72ba590bf06d8730637) |
| fb6622b | apps/site/index.html | [Benchmark table edit](https://github.com/GC-WORK11/witness/commit/fb6622b9206a11fbb4279f66f93a688128429b9e) |
| 7eeaa81 | apps/index.html and apps/witness.js | [Playground interaction change](https://github.com/GC-WORK11/witness/commit/7eeaa8105699a496eba5cf3b4521a1dbd18ebb71) |

**First answer** — “Three commits touched three files. Two commits edited the public site. One changed both the playground page and its script.” File names and links to the supporting objects must be visible. If product labels cannot be grounded, use path names.

**Save three questions.** A asks for all touched files. B asks which files were touched by at least two distinct commits. C asks which commits touched apps/witness.js.

1. Open the benchmark edit. In the public HTML diff, the displayed nDCG@10 cell changed from 84.81 to 85.83. This is evidence about a page edit. The diff alone says nothing about how a benchmark performed.
2. Exclude only the link from fb6622b to apps/site/index.html. A still has three files, with one fewer supporting commit. B loses its only result. C stays identical. The public history still lists all three commits.
3. The onscreen summary should say **“1 answer changed · 1 lost a source · 1 unchanged”**. The site file stays in place. Its two evidence strokes become one. Keep the excluded link visible in the correction log.
4. In a separate check, save “Which files were touched exactly once?” Excluding the same link newly qualifies apps/site/index.html. This catches evaluators that inspect only currently displayed results.
5. Undo on the pinned snapshot. Compare the sorted answer IDs, full support paths, source versions and highlighted ranges with the original. The correction log retains both actions.
6. Repeat with an unrelated public repository and a different range chosen at runtime. Clear the cache and reload to rule out a special case.

**Second search** — “When did the image recipe start including films-data.js?” The cited Dockerfile change adds the asset to a COPY instruction. The interface can say the build definition changed. Whether the image was subsequently deployed requires a deployment record. [Actual Dockerfile edit](https://github.com/GC-WORK11/witness/commit/c8d1371994fb107fbff4f247fbfbe78c1476ebbb)

## 6 · Three-source connector contract

### Project scope and authority

Offer a single project setup sheet. Choose a GitHub repository, branch and workflow, a Sentry organization, project and environment, and one Stripe account and mode. Show inclusive coverage start, exclusive end and current gaps for each source. Enable each connection independently. Keep useful single-source questions active during setup. Require an explicit product mapping if one Stripe account serves multiple projects. Offer account-wide results with that scope stated when a product cannot be isolated.

Use provider-supported installation or authorization flows with read-only access to the required records. Store credentials in server-managed secrets. Restrict every result to the intersection of the viewer's current source permissions. Recompute views and clear derived sensitive summaries when access changes. A public repository must never expose private financial or error data. Do not include payment or customer details in share URLs, logs, analytics, prompts or a public WASM bundle.

| Provider | Source record and identity | Meaning and limitations |
| --- | --- | --- |
| GitHub Actions | Repository, workflow, run, attempt, conclusion, verified completion timestamp and revision | Use the latest qualifying successful completion before the payment in the selected workflow. Prefer an actual completion record. If only an update time is known, label it or omit the elapsed claim. A passing run alone gives no production deployment time. |
| Sentry | Organization, project, issue ID, event ID, occurrence time, environment and release | Check the earliest retained matching event in the selected scope. Issue-wide firstSeen can refer to another environment or earlier release. Show “first observed” with the covered interval. Suppress sensitive request bodies, stack locals and personal data. |
| Stripe | Account, mode, event ID, PaymentIntent ID, event creation time, amount received and currency | Use a live payment_intent.succeeded event with positive amount received. Count a payment once per account and PaymentIntent. A retry, checkout session creation or authorization alone cannot count. Refunds and disputes are subsequent facts. Display original currency using its minor-unit rules. |

Use authorized backfill, then verified webhooks with idempotent processing and periodic reconciliation. Keep provider event time, ingestion time and correction time separate. Store UTC and display the selected timezone. Accept out-of-order arrivals, ties and delayed payments. Stripe's Events list covers up to 30 days. A longer claim needs independently complete retained history with verified success timestamps. A PaymentIntent creation time cannot stand in for success time. Show “earliest observed since …” when coverage is partial. A Stripe test-mode exercise must say “Test mode” on every relevant surface.

**What first means** — Default to the first qualifying observed payment in the selected project, mode and date window. Indicate scope next to the answer. Offer “first ever” only when the relevant account history from inception is complete. Find the earliest qualifying Sentry error between the selected build and payment for the “in between” sentence. Do not imply that it was the first bug in the entire application. Missing data should narrow the sentence. If events tie at source precision, report the tie.

**How evidence connects** — Persist exact SHA or verified release mappings for build-to-error associations. A provider ID or trusted project correlation field can support a more specific relationship when available. Otherwise present cross-provider records as a timeline. Preserve unmapped events. Keep any manually proposed mappings visible, reversible and scoped. Never join people or transactions by matching personal data or proximity in time.

**Cross-source repair test** — Insert a late, authorized 09:06 payment in the test history. The first payment moves to 09:06, the interval becomes six minutes and the 09:12 error falls outside the interval. Assert all saved answers and receipts match a full recomputation. Replay the event twice, add an earlier test-mode payment, disconnect Sentry, revoke Stripe access, then repeat with a different project. Verify deduplication, mode isolation, redaction and honest partial coverage. Use isolated tests for invented events. Production data must come from the connected providers.

[Sentry issue details](https://docs.sentry.io/api/events/retrieve-an-issue/) · [Sentry issue events](https://docs.sentry.io/api/events/list-an-issues-events/) · [Stripe payment status](https://docs.stripe.com/payments/payment-intents/verifying-status) · [Stripe event history](https://docs.stripe.com/api/events/list)

### GitHub history and Actions

### Access and lifecycle

- Accept a GitHub repository URL, owner/repo, commit permalink, or GitHub comparison URL. Parse against the GitHub host and resolve through GitHub APIs. Preserve slash-containing refs and encoded path segments. Confirm ambiguous ref/path splits. Use canonical repository IDs across renames.
- Public preview can use GitHub's public REST endpoints within available quotas. Explain incomplete scans and offer connection for more capacity. Make the first result useful before requesting deep history.
- For private or ongoing access use a GitHub App. Distinguish user sign-in from installation and repository selection. Show the organization and selected repositories before sync. Handle organization approval pending, denied access, cancel and partial access.
- Request read access to metadata, contents, pull requests, Actions and deployments for the respective features. Add Checks access only if showing independent check runs. Derive workflow and deployment facts from the correct event or API object. Explain access in plain language on the connect sheet. [GitHub App permissions](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/choosing-permissions-for-a-github-app)
- Installation credentials stay server-side. Scope every read, stream, cache, saved answer, export and receipt to the workspace and repository with current user access. Recheck access on reconnect. On removal block reads immediately, invalidate local snapshots and apply the documented retention policy. Provide disconnect and delete-data actions.

### Backfill and ongoing sync

| Source | Capture | Interpretation |
| --- | --- | --- |
| Commits and parents | Full SHA, parents in order, authored and committed times, subject, path records, status, rename pair and selected parent | A path was touched relative to that parent. Default merge view uses first parent and labels it. |
| Pull requests | Number, base/head, state, merge time, associated commits and merge SHA | GitHub association, with squash and rebase cases handled explicitly. Avoid inferring membership from a title. |
| Actions | Workflow and run IDs, event, head SHA, attempt, status, conclusion, start and end | Keep failed and successful attempts. Pending, cancelled, skipped and failed have distinct states. |
| Tags and releases | Release ID, tag object, peeled commit, publication and observation times | Published version and the tag target observed then. A tag may move. |
| Deployments | Deployment ID, SHA, environment and ordered status events | Distinguish requested, successful, failed and inactive. Require evidence of success before saying deployed. |

1. Resolve refs once and pin immutable SHAs. Describe the chosen topology, branch and window. For divergent comparisons show the merge base and the reachable head-side commits. Separate net file differences from per-commit touches.
2. Backfill in resumable pages. Follow GitHub pagination, deduplicate by stable identity, checkpoint each source independently and publish atomic snapshot revisions. Compare responses can omit files on large ranges. Page commit details separately. For oversized, binary, generated or unavailable diffs expose coverage per object. Never convert a provider limit into a complete scan. [Commit and compare API](https://docs.github.com/en/rest/commits/commits)
3. Subscribe to relevant push, pull request, workflow run, deployment, deployment status, release and installation events. Authenticate deliveries, acknowledge quickly, queue durable processing and deduplicate redeliveries. Handle late events and reruns without overwriting history. Reconcile missing intervals from GitHub after outages. [Webhook catalog](https://docs.github.com/en/webhooks/webhook-events-and-payloads) · [Workflow runs](https://docs.github.com/en/rest/actions/workflow-runs)
4. On force-push or tag movement, create a new ref observation. Preserve authorized pinned snapshots. Distinguish commits leaving a branch from manual exclusion. Cache immutable objects by SHA within the correct authorization boundary.
5. Process repository text as data. Render patches and messages safely. Do not execute repository scripts during indexing. Fetch minimal context on demand and keep private diffs out of analytics and model calls by default.

## 7 · Rust, receipts and correction

### One source of truth

Use the Rust core for typed facts, deterministic evaluation and explanation. Keep Git history extraction and GitHub transport in adapters. Axum owns authorization, sync, durable snapshots, saved investigations and authoritative correction commits. Add a thin WASM binding around the same pure evaluator for responsive previews over a bounded, authorized subset. Run it in a Web Worker. Keep networking, secrets, persistence and process-specific dependencies out of the portable core.

Use a database already supported by the repository when suitable. Otherwise use PostgreSQL for durable workspace, snapshot, event, support and correction records. Keep a local development path documented. Version the serialized graph and query contracts. A full repository does not need to fit in the browser.

| Record | Required identity and semantics |
| --- | --- |
| Observation | Workspace, provider repository ID, source type, native ID, source revision or payload hash, source time, capture time, completeness. |
| Receipt | Observation ID, pinned URL, original text or stable field locator, exact quote when text exists, hashes and range unit. Store half-open UTF-8 byte offsets into immutable original bytes. Convert for browser display and test Unicode, CRLF and repeated text. |
| Assertion | Stable ID, typed subject, relationship, object, relevant scope such as parent or attempt, supporting receipt IDs, extractor version and validity history. Separate independent evidence from duplicates of one delivery. |
| Snapshot | Pinned refs, covered time and ancestry, source checkpoints, permission scope and version. |
| Saved question | Owner, scope, canonical query, interpretation version, snapshot, correction revision, ordered answer IDs, complete proof paths and dependency keys. |
| Correction | Actor, target type and ID, investigation, expected revision, idempotency key, reason if supplied, timestamp and inverse action. |

### Query and repair contract

- Resolve intent into a constrained, inspectable plan over paths, commits, refs, runs and time. Support deterministic filters, counts, joins and exclusions before introducing model assistance. A model may propose a plan or summarize verified rows. Require source references for each factual clause. Unsupported requests get a clear limit or a clarifying question.
- Treat **exclude receipt**, **exclude relationship** and **exclude source observation** as distinct operations. Start with the relationship action. Name its scope and affected questions in preview. Default to the current investigation. Keep original history readable.
- Index direct dependencies and query predicates, including thresholds, negatives, alternative paths, joins and currently absent candidates. A newly enabled result may have no prior visible proof. Fall back to full recomputation whenever safe skipping is uncertain.
- Evaluate baseline and proposed answers against the same snapshot. Compare membership and complete support independently. Classify gained, lost, surviving with changed proof, unchanged and unresolved. Show an answer with multiple deltas once in summary counts. Reveal per-row details below.
- Apply corrections atomically using the expected revision. Discard late previews. A WASM preview must state when its coverage is incomplete. Replace it with the server result before persisting. Conflicting edits require re-evaluation. Undo applies an inverse event, preserving intervening edits. Offer exact restoration of a pinned historical state separately when newer changes exist.
- Test against an independent full recomputation over the **same effective inputs after the edit**. Compare every saved question, including skipped and previously empty ones. Verify every receipt on every surviving path. Keep failing cases and measure elapsed time, memory, scanned objects and actual skip counts.

### Browser and service boundary

| Capability | Request | Result |
| --- | --- | --- |
| Resolve and sync | Repo locator, selected refs, depth and workspace | Canonical identity, access state, job ID and progressive source coverage |
| History | Snapshot, cursor, range, path and parent policy | Events, next cursor, refs, graph neighborhood and coverage |
| Ask and save | Snapshot, question or structured plan, investigation revision | Interpreted query, answer rows, proof IDs, limits and optional saved question ID |
| Inspect | Receipt ID within authorized scope | Pinned source, excerpt, highlight, location and supporting relationship |
| Preview | Edit target, action, base snapshot and expected revision | Affected questions, membership and proof differences, completeness |
| Apply or undo | Confirmed target or inverse, expected revision and idempotency key | New revision, committed delta, correction event and restore availability |

Use a resumable server-sent event stream for sync and refresh progress. Keep ordinary reads and mutations on typed HTTP endpoints. Include request identity and snapshot revision in responses. The browser must recover after a reload or stream disconnect without replaying edits.

## 8 · Frontend implementation map

- **Vite + React + TypeScript** — use the existing package manager and stable compatible versions. Organize around connect, history, investigation, receipts and saved views. Use URL state for scope and selection, server cache for remote data and local state for transient interactions. Keep private query text out of share URLs.
- **Tailwind CSS through PostCSS** — for a new Tailwind v4 setup use the official PostCSS integration once. Keep Vite as the build tool and avoid processing Tailwind twice. Map semantic color, radius, type, motion and glass tokens to theme variables. [Tailwind PostCSS](https://tailwindcss.com/docs/installation/using-postcss)
- **shadcn/ui** — own the generated component source. Use Radix-based Command and Popover for ref selection, Dialog for access, Sheet for receipts, Tabs for views, ScrollArea for long lists, Tooltip for supplementary detail and Sonner for transient status. Restyle them to the materials above. Keep undo reachable outside the toast. [shadcn with Vite](https://ui.shadcn.com/docs/installation/vite)
- **Motion for React** — use shared layout for the mark, range lens and surviving rows. Prefer native CSS for simple focus and hover. Use lightweight vector paths for the visible ancestry and proof links. Compute layout outside the main thread if traces show a bottleneck. Virtualize long lists while retaining accessible navigation.
- **Data** — TanStack Query for server state and cancellation if the project has no equivalent. Key requests by workspace, repository, snapshot, plan and correction revision. Load the WASM worker and heavy diff viewer after the first usable screen. On WASM failure preserve the full server path.
- **Accessibility** — keyboard access to every action, visible focus, descriptive icon labels, logical focus restoration, diff text alternatives and polite announcements of committed changes. Never rely on red/green alone. Test keyboard-only flow, screen reader landmarks, 200% zoom, reduced motion and contrast modes.

### Component responsibilities

| Piece | Owns | Critical behavior |
| --- | --- | --- |
| ProjectComposer | URL recognition, query drafting and current scope | Switches mode only after repository confirmation. Preserves a draft during auth. |
| HistoryRail | Temporal range, ancestry, zoom and selection | Every selectable mark maps to source objects. Equivalent list view. |
| AnswerDocument | Summary, ordered answer rows, citations and follow-ups | Stable positions for surviving results. Uncertainty stays adjacent to its claim. |
| ProofPath | Small selected graph and accessible path list | Same evidence IDs in graph, prose, diff and correction preview. |
| ReceiptSheet | Diff, field value, context and source link | Never fetch another ref silently. Return focus on close. |
| ChangeSummary | Changed membership and support, undo and history | One revision throughout. Pending and committed states visually distinct. |
| SyncStatus | Per-source coverage and retry | Keep partial answers useful and qualify every count. |

## 9 · Build order and release gates

| Step | Deliverable | Exit evidence |
| --- | --- | --- |
| 1 · History | Public URL to paginated history, immutable comparison and source inspector | The three-commit example and a second user-selected repo match GitHub. |
| 2 · Correction | Rust query plans, saved questions, correction log and undo | The four-question oracle passes. Reload preserves scope. A second investigation remains independent. |
| 3 · Experience | Responsive entry, timeline scrub, inspector, typography, glass and motion | Real screens at 1440×900, 1024×768, 390×844 and 320×700. Verify long names, keyboard and touch. |
| 4 · GitHub App | Selected repository access, durable backfill, event sync and reconciliation | Verify authorized private access, denial, revoked access, duplicate delivery, force-push, missing page and workflow rerun. Report any blocked tests explicitly. |
| 4a · Sentry and Stripe | Read-only connectors, scope mapping, live/test separation, combined milestone search and source inspectors | Demonstrate authorized records from all three providers. Verify the timeline, partial history, correction, late event and undo. Separate test-mode evidence from live verification. Never make a real charge to test. |
| 5 · Browser engine | WASM preview and server confirmation | Identical ordered IDs and full proofs for equivalent complete inputs. Partial browser slices defer to the server. |
| 6 · Quality | Profile, accessibility audit, end-to-end replay and handoff | Clean install, production build, real-repo demonstration, measured results, known gaps and reproducible instructions. |

### Failure cases worth keeping forever

- A merge with two parents, a renamed Unicode path, an empty commit, two identical subjects, a large binary, a tag that moves, a deleted branch and an incomplete comparison.
- A repository with more than 1,000 changes. Repeat at different page sizes and verify identical IDs. Exclude the last matching link. Include an unrelated saved question with nonempty proofs. Compare every skipped result to the full post-edit recomputation.
- A failed run followed by a successful retry on the same SHA. Show both attempts. A release exists but no production deployment is recorded. Ask whether it shipped.
- Two links sharing one file, a single link with independent receipts, a duplicate webhook, a threshold crossing, an answer outside the displayed proof and an undo after another edit.
- A slow search finishing after a repo switch, a correction during sync, a permission loss while the sheet is open, a disconnected worker and a reload after confirmation.
- Cross-workspace isolation for source reads, stream reconnects, receipt links, caches, saved views and corrections. Keep test fixtures isolated from public data.

### Performance goals and proof

Target p75 LCP at or below 2.5 s, INP at or below 200 ms and CLS at or below 0.1 for the entry experience. Target a local preview within 100 ms for a documented bounded graph. Measure cold GitHub fetch, first usable history, full sync, correction preview, authoritative correction, undo and peak memory separately. Report hardware, browser, project size, sample count and cache state. Distinguish lab measurements from field percentiles. Keep misses visible.

### What to return to the owner

1. A runnable website and exact clean-start steps, GitHub App, Sentry and Stripe configuration, environment variable names, database setup, WASM build and tests.
2. A short visual walkthrough of the combined first-payment search using authorized, redacted records, followed by the public GitHub comparison and a different real project selected live. Include the source behind the claim, a surviving answer, a lost answer, a newly enabled answer and undo.
3. Desktop and phone captures of entry, loaded project, source, correction and restored state. Include one honest empty or partial result.
4. A compact verification table identifying the tested revision, actual pass/fail/blocked outcomes, measured costs and remaining gaps. Keep deployment status explicit.

**The final check** — hand a maintainer the URL and ask them to find a change, inspect the exact source, dispute one link, and explain why another answer survived. If they need a narrated tour to do that, simplify the interface.
