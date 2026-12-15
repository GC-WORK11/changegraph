//! changegraph-api: the search surface over the correction-aware graph.
//! Ingestion (git compare ranges), deterministic query evaluation, Claude-composed
//! answers constrained to verified rows, exact correction impact with undo.

use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use changegraph_core::{ChangeGraph, Fact, FactKind};
use changegraph_ingest_git::{ingest_range, CommitMeta};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tower_http::{cors::CorsLayer, services::ServeDir};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
enum Plan {
    TouchedFilesUnion,
    FilesTouchedByAtLeast(usize),
    FilesTouchedExactly(usize),
    CommitsTouchingPath(String),
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
struct EvalRow {
    label: String,
    support_fact_ids: Vec<String>,
    support_commits: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
struct EvalResult {
    rows: Vec<EvalRow>,
    row_count: usize,
    support_count: usize,
}

#[derive(Debug, Clone, Serialize)]
struct SavedQuestion {
    id: String,
    text: String,
    plan: Plan,
    answer_text: String,
    eval: EvalResult,
}

#[derive(Debug, Clone, Serialize)]
struct CorrectionEvent {
    action: String,
    fact_id: String,
    at_unix: i64,
    summary: String,
}

struct App {
    graph: ChangeGraph,
    commits: Vec<CommitMeta>,
    questions: Vec<SavedQuestion>,
    log: Vec<CorrectionEvent>,
    repo_label: String,
    base: String,
    head: String,
    ingest_note: String,
    anthropic_key: Option<String>,
    gh_tokens: HashMap<String, String>,
}

type Shared = Arc<Mutex<App>>;

fn now_unix() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}

#[tokio::main]
async fn main() {
    let key = std::env::var("ANTHROPIC_API_KEY").ok();
    let state: Shared = Arc::new(Mutex::new(App {
        graph: ChangeGraph::default(),
        commits: Vec::new(),
        questions: Vec::new(),
        log: Vec::new(),
        repo_label: String::new(),
        base: String::new(),
        head: String::new(),
        ingest_note: "nothing ingested yet — paste a GitHub repository or comparison".into(),
        anthropic_key: key,
        gh_tokens: HashMap::new(),
    }));
    let static_dir = std::env::var("CG_STATIC").unwrap_or_else(|_| "web-dist".to_string());
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/v1/debug-env", get(debug_env))
        .route("/auth/github/login", get(gh_login))
        .route("/auth/github/callback", get(gh_callback))
        .route("/v1/gh/repos", get(gh_repos))
        .route("/v1/ingest", post(ingest))
        .route("/v1/state", get(get_state))
        .route("/v1/ask", post(ask))
        .route("/v1/facts/{id}/exclude", post(exclude))
        .route("/v1/facts/{id}/restore", post(restore))
        .route("/v1/facts", get(list_facts))
        .nest_service("/static", ServeDir::new(static_dir.clone()))
        .fallback_service(ServeDir::new(static_dir))
        .layer(CorsLayer::permissive())
        .with_state(state);
    let port = std::env::var("PORT").unwrap_or_else(|_| "7676".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await.unwrap();
    println!("changegraph-api on :{port}");
    axum::serve(listener, app).await.unwrap();
}

async fn debug_env() -> Json<serde_json::Value> {
    let v = std::env::var("ANTHROPIC_API_KEY").ok();
    Json(serde_json::json!({
        "anthropic_key_present": v.is_some(),
        "anthropic_key_len": v.as_ref().map(|s| s.len()),
        "anthropic_key_prefix": v.as_ref().map(|s| s.chars().take(10).collect::<String>()),
        "anthropic_key_trailing_ws": v.as_ref().map(|s| s.len() != s.trim().len()),
        "port_env": std::env::var("PORT").ok(),
    }))
}


// ---------- github oauth ----------
async fn gh_login() -> impl axum::response::IntoResponse {
    match std::env::var("GITHUB_CLIENT_ID").ok() {
        Some(cid) => {
            let url = format!(
                "https://github.com/login/oauth/authorize?client_id={}&scope=repo&redirect_uri={}",
                cid,
                std::env::var("GITHUB_CALLBACK_URL").unwrap_or_else(|_| "/auth/github/callback".into())
            );
            axum::response::Redirect::temporary(&url)
        }
        None => axum::response::Redirect::temporary("/#oauth-not-configured"),
    }
}

#[derive(serde::Deserialize)]
struct GhCallbackQuery { code: Option<String> }

async fn gh_callback(State(state): State<Arc<Mutex<App>>>, axum::extract::Query(q): axum::extract::Query<GhCallbackQuery>) -> impl axum::response::IntoResponse {
    let Some(code) = q.code else {
        return axum::response::Redirect::temporary("/#oauth-error");
    };
    let cid = std::env::var("GITHUB_CLIENT_ID").unwrap_or_default();
    let secret = std::env::var("GITHUB_CLIENT_SECRET").unwrap_or_default();
    let client = reqwest::Client::new();
    let token = if let Ok(r) = client
        .post("https://github.com/login/oauth/access_token")
        .header("accept", "application/json")
        .header("user-agent", "changegraph-demo")
        .json(&serde_json::json!({"client_id": cid, "client_secret": secret, "code": code}))
        .send()
        .await
    {
        let v: serde_json::Value = r.json().await.unwrap_or(serde_json::json!({}));
        v.get("access_token").and_then(|t| t.as_str()).map(|s| s.to_string())
    } else {
        None
    };
    let _ = token;
    match token {
        Some(tok) => {
            let sid = format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos() as u64 ^ d.as_secs()).unwrap_or(0));
            state.lock().unwrap().gh_tokens.insert(sid.clone(), tok);
            axum::response::Redirect::temporary(&format!("/#gh-session={}", sid))
        }
        None => axum::response::Redirect::temporary("/#oauth-denied"),
    }
}

async fn gh_repos(State(state): State<Arc<Mutex<App>>>, headers: axum::http::HeaderMap) -> impl axum::response::IntoResponse {
    let sid = headers.get("x-gh-session").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let token = state.lock().unwrap().gh_tokens.get(&sid).cloned();
    let Some(tok) = token else {
        return Json(serde_json::json!({"ok": false, "error": "no github session"}));
    };
    let client = reqwest::Client::new();
    let r = client
        .get("https://api.github.com/user/repos?per_page=100&sort=updated")
        .header("authorization", format!("bearer {}", tok))
        .header("accept", "application/vnd.github+json")
        .header("user-agent", "changegraph-demo")
        .send()
        .await;
    match r {
        Ok(resp) => {
            let v: serde_json::Value = resp.json().await.unwrap_or(serde_json::json!([]));
            let repos: Vec<serde_json::Value> = v.as_array().cloned().unwrap_or_default().iter().take(100).map(|r| serde_json::json!({
                "full_name": r.get("full_name").and_then(|x| x.as_str()).unwrap_or(""),
                "private": r.get("private").and_then(|x| x.as_bool()).unwrap_or(false),
                "description": r.get("description").and_then(|x| x.as_str()).unwrap_or(""),
                "language": r.get("language").and_then(|x| x.as_str()).unwrap_or(""),
                "stars": r.get("stargazers_count").and_then(|x| x.as_u64()).unwrap_or(0),
                "pushed_at": r.get("pushed_at").and_then(|x| x.as_str()).unwrap_or(""),
            })).collect();
            Json(serde_json::json!({"ok": true, "repos": repos}))
        }
        Err(_) => Json(serde_json::json!({"ok": false, "error": "github api unreachable"})),
    }
}

// ---------- ingestion ----------

#[derive(Deserialize)]
struct IngestReq {
    input: String,
    gh_session: Option<String>,
}

fn parse_compare(input: &str) -> Option<(String, String, String)> {
    // https://github.com/OWNER/REPO/compare/BASE...HEAD
    let re = input.trim();
    if let Some(ix) = re.find("github.com/") {
        let rest = &re[ix + "github.com/".len()..];
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() >= 4 && parts[2] == "compare" {
            let range = parts[3].split('?').next().unwrap_or(parts[3]);
            if let Some((b, h)) = range.split_once("...") {
                return Some((format!("{}/{}", parts[0], parts[1]), b.to_string(), h.to_string()));
            }
        }
        if parts.len() >= 2 {
            return Some((format!("{}/{}", parts[0], parts[1]), String::new(), String::new()));
        }
    }
    // owner/repo bare
    let t = re.trim_matches('/');
    if t.matches('/').count() == 1 && !t.contains(' ') {
        return Some((t.to_string(), String::new(), String::new()));
    }
    None
}

async fn ingest(State(s): State<Shared>, Json(req): Json<IngestReq>) -> Json<serde_json::Value> {
    let parsed = match parse_compare(&req.input) {
        Some(p) => p,
        None => {
            return Json(serde_json::json!({
                "ok": false,
                "error": "could not parse — use a GitHub compare URL (…/compare/base...head) or owner/repository",
            }))
        }
    };
    let (repo_label, base_in, head_in) = parsed;
    let gh_session_token: Option<String> = req.gh_session.as_deref().and_then(|sid| {
        s.lock().unwrap().gh_tokens.get(sid).cloned()
    });
    let slug = repo_label.replace('/', "-");
    let dest = format!("/tmp/cg-repos/{slug}");
    std::fs::create_dir_all("/tmp/cg-repos").ok();
    let t0 = std::time::Instant::now();
    if !std::path::Path::new(&format!("{dest}/.git")).exists() {
        let clone_url = match gh_session_token.as_deref() {
            Some(tok) => format!("https://x-access-token:{tok}@github.com/{repo_label}.git"),
            None => format!("https://github.com/{repo_label}.git"),
        };
        let out = std::process::Command::new("git")
            .args(["clone", "--no-checkout", &clone_url, &dest])
            .output();
        match out {
            Ok(o) if o.status.success() => {}
            Ok(o) => {
                return Json(serde_json::json!({
                    "ok": false,
                    "error": format!("we can't open this repository with the current access: {}", String::from_utf8_lossy(&o.stderr).chars().take(200).collect::<String>()),
                }))
            }
            Err(e) => return Json(serde_json::json!({"ok": false, "error": format!("git unavailable: {e}")})),
        }
    } else {
        std::process::Command::new("git").args(["-C", &dest, "fetch", "origin"]).output().ok();
    }
    // resolve base/head: explicit compare, else last ~24 commits of default branch
    let resolve = |r: &str| -> Option<String> {
        let out = std::process::Command::new("git")
            .args(["-C", &dest, "rev-parse", r])
            .output().ok()?;
        if out.status.success() {
            Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
        } else { None }
    };
    let head = if head_in.is_empty() { resolve("origin/HEAD").or_else(|| resolve("origin/main")).or_else(|| resolve("origin/master")) } else { resolve(&head_in) };
    let head = match head {
        Some(h) => h,
        None => return Json(serde_json::json!({"ok": false, "error": "could not resolve the head revision — check the ref"})),
    };
    let base = if base_in.is_empty() {
        // default: 24 commits back from head, or root if shallow
        let out = std::process::Command::new("git")
            .args(["-C", &dest, "rev-parse", &format!("{head}~24")])
            .output().ok();
        out.and_then(|o| if o.status.success() { Some(String::from_utf8_lossy(&o.stdout).trim().to_string()) } else { None })
    } else { resolve(&base_in) };
    let base = match base {
        Some(b) => b,
        None => return Json(serde_json::json!({"ok": false, "error": "could not resolve the base revision — the range may exceed cloned history"})),
    };

    let mut app = s.lock().unwrap();
    app.graph = ChangeGraph::default();
    app.questions.clear();
    match ingest_range(&dest, &base, &head, &mut app.graph) {
        Ok(mut metas) => {
            metas.sort_by_key(|m| m.time_unix);
            let n_facts = app.graph.facts.len();
            let n = metas.len();
            app.commits = metas;
            app.repo_label = repo_label.clone();
            app.base = base[..8.min(base.len())].to_string();
            app.head = head[..8.min(head.len())].to_string();
            app.log.clear();
            let files: std::collections::BTreeSet<String> = app.commits.iter().flat_map(|c| c.files.clone()).collect();
            app.ingest_note = format!("{n} commits loaded · {} files touched", files.len());
            Json(serde_json::json!({
                "ok": true,
                "repo": repo_label,
                "base": app.base, "head": app.head,
                "commits": n,
                "facts": n_facts,
                "files": files.len(),
                "elapsed_ms": t0.elapsed().as_millis(),
            }))
        }
        Err(e) => Json(serde_json::json!({"ok": false, "error": format!("ingest failed: {e}")})),
    }
}

// ---------- query evaluation (deterministic, inspectable) ----------

fn touch_pairs(app: &App) -> Vec<(String, String, String, bool)> {
    // (file, sha8, fact_id, live)
    let mut out = Vec::new();
    for f in &app.graph.facts {
        if let FactKind::CommitTouches { commit, component } = &f.kind {
            out.push((component.clone(), commit.clone(), f.id.to_string(), f.live));
        }
    }
    out
}

fn evaluate(plan: &Plan, app: &App, live_only: bool) -> EvalResult {
    let pairs = touch_pairs(app);
    let live: Vec<_> = pairs.iter().filter(|p| !live_only || p.3).collect();
    let mut rows = Vec::new();
    match plan {
        Plan::TouchedFilesUnion | Plan::FilesTouchedByAtLeast(_) | Plan::FilesTouchedExactly(_) => {
            let mut by_file: std::collections::BTreeMap<String, Vec<(String, String)>> = std::collections::BTreeMap::new();
            for (file, sha8, fid, _) in &live {
                by_file.entry(file.clone()).or_default().push((sha8.clone(), fid.clone()));
            }
            for (file, sup) in by_file {
                let mut commits: Vec<String> = sup.iter().map(|s| s.0.clone()).collect();
                commits.sort();
                commits.dedup();
                let keep = match plan {
                    Plan::TouchedFilesUnion => true,
                    Plan::FilesTouchedByAtLeast(n) => commits.len() >= *n,
                    Plan::FilesTouchedExactly(n) => commits.len() == *n,
                    _ => false,
                };
                if keep {
                    rows.push(EvalRow {
                        label: file,
                        support_fact_ids: sup.iter().map(|s| s.1.clone()).collect(),
                        support_commits: commits,
                    });
                }
            }
        }
        Plan::CommitsTouchingPath(path) => {
            let mut seen: std::collections::BTreeMap<String, Vec<String>> = std::collections::BTreeMap::new();
            for (file, sha8, fid, _) in &live {
                if file == path {
                    seen.entry(sha8.clone()).or_default().push(fid.clone());
                }
            }
            for (sha8, fids) in seen {
                rows.push(EvalRow { label: sha8.clone(), support_fact_ids: fids, support_commits: vec![sha8] });
            }
        }
        Plan::Unknown => {}
    }
    let support_count = rows.iter().map(|r| r.support_fact_ids.len()).sum();
    EvalResult { row_count: rows.len(), rows, support_count }
}

fn parse_plan(q: &str, app: &App) -> Plan {
    let ql = q.to_lowercase();
    // path-targeted: find any known file path mentioned in the question
    let mut files: Vec<String> = app.commits.iter().flat_map(|c| c.files.clone()).collect();
    files.sort();
    files.dedup();
    if ql.contains("which commits") || ql.contains("what commits") {
        for f in &files {
            if ql.contains(&f.to_lowercase()) {
                return Plan::CommitsTouchingPath(f.clone());
            }
        }
    }
    if ql.contains("exactly once") || (ql.contains("exactly") && ql.contains("one commit")) {
        return Plan::FilesTouchedExactly(1);
    }
    if ql.contains("at least two") || ql.contains("two or more") || ql.contains("at least 2") || ql.contains("multiple commits") || ql.contains("distinct commits") {
        return Plan::FilesTouchedByAtLeast(2);
    }
    if ql.contains("file") || ql.contains("touch") || ql.contains("changed") {
        return Plan::TouchedFilesUnion;
    }
    Plan::Unknown
}

fn plan_description(plan: &Plan) -> String {
    match plan {
        Plan::TouchedFilesUnion => "union of per-commit touched paths".into(),
        Plan::FilesTouchedByAtLeast(n) => format!("files touched by at least {n} distinct commits"),
        Plan::FilesTouchedExactly(n) => format!("files touched by exactly {n} commit(s)"),
        Plan::CommitsTouchingPath(p) => format!("commits touching {p}"),
        Plan::Unknown => "unstructured — outside the deterministic plan shapes".into(),
    }
}

// ---------- Claude composition ----------

async fn claude_compose(key: &str, question: &str, eval_res: &EvalResult, app_repo: &str, window: &str) -> Option<String> {
    let rows_text: Vec<String> = eval_res.rows.iter().map(|r| {
        format!("- {} (supporting commits: {})", r.label, r.support_commits.join(", "))
    }).collect();
    let evidence = if rows_text.is_empty() { "no rows".to_string() } else { rows_text.join("\n") };
    let body = serde_json::json!({
        "model": "claude-haiku-5-5",
        "max_tokens": 600,
        "system": "You are the answer engine inside Changegraph, a search engine for software history. Compose the answer strictly and only from the verified evidence rows provided — every factual clause must come from a row. Never invent files, commits or causality. One to three short sentences, plain and precise. Lead with the direct answer. If rows are empty, say there is no supporting evidence in the ingested record — never claim anything about the world beyond the record. Do not use markdown headers.",
        "messages": [{"role": "user", "content": format!(
            "Repository: {app_repo}\nWindow: {window}\nQuestion: {question}\nVerified evidence rows (deterministic evaluation over the correction-aware graph):\n{evidence}\n\nCompose the answer."
        )}]
    });
    let client = reqwest::Client::new();
    let resp = client.post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .timeout(std::time::Duration::from_secs(25))
        .send().await.ok()?;
    if !resp.status().is_success() { return None; }
    let v: serde_json::Value = resp.json().await.ok()?;
    v["content"].as_array().and_then(|arr| {
        arr.iter().find_map(|b| if b["type"].as_str() == Some("text") { b["text"].as_str() } else { None })
    }).map(|s| s.trim().to_string())
}

fn template_answer(plan: &Plan, eval_res: &EvalResult) -> String {
    match (plan, eval_res.row_count) {
        (_, 0) => "No supporting evidence in the ingested record for this question — absence of support here is not a claim about the world.".into(),
        (Plan::TouchedFilesUnion, n) => format!("{n} file(s) touched across the ingested commits."),
        (Plan::FilesTouchedByAtLeast(x), n) => format!("{n} file(s) touched by at least {x} distinct commits."),
        (Plan::FilesTouchedExactly(x), n) => format!("{n} file(s) touched by exactly {x} commit(s)."),
        (Plan::CommitsTouchingPath(p), n) => format!("{n} commit(s) touched {p}."),
        (Plan::Unknown, _) => "This question is outside the deterministic plan shapes I can verify — ask about touched files or which commits touched a path.".into(),
    }
}

#[derive(Deserialize)]
struct AskReq {
    question: String,
    #[serde(default)]
    save: bool,
}

async fn ask(State(s): State<Shared>, Json(req): Json<AskReq>) -> Json<serde_json::Value> {
    let (plan, eval_res, key, repo, window) = {
        let app = s.lock().unwrap();
        let plan = parse_plan(&req.question, &app);
        let eval_res = evaluate(&plan, &app, true);
        let window = format!("{}…{} ({} commits)", app.base, app.head, app.commits.len());
        (plan, eval_res, app.anthropic_key.clone(), app.repo_label.clone(), window)
    };
    let mut composed = None;
    if let Some(k) = &key {
        composed = claude_compose(k, &req.question, &eval_res, &repo, &window).await;
    }
    let engine = if composed.is_some() { "claude-haiku-5-5" } else { "deterministic-template" };
    let answer = composed.unwrap_or_else(|| template_answer(&plan, &eval_res));
    let mut app = s.lock().unwrap();
    let qid = Uuid::new_v4().to_string();
    if req.save {
        app.questions.push(SavedQuestion {
            id: qid.clone(),
            text: req.question.clone(),
            plan: plan.clone(),
            answer_text: answer.clone(),
            eval: eval_res.clone(),
        });
    }
    Json(serde_json::json!({
        "ok": true,
        "question_id": qid,
        "answer": answer,
        "engine": engine,
        "interpretation": plan_description(&plan),
        "rows": eval_res.rows,
        "row_count": eval_res.row_count,
        "support_count": eval_res.support_count,
        "saved": req.save,
    }))
}

// ---------- correction ----------

fn classify(before: &EvalResult, after: &EvalResult) -> &'static str {
    let b_labels: std::collections::BTreeSet<_> = before.rows.iter().map(|r| r.label.clone()).collect();
    let a_labels: std::collections::BTreeSet<_> = after.rows.iter().map(|r| r.label.clone()).collect();
    if b_labels != a_labels {
        "changed"
    } else if after.support_count < before.support_count {
        "lost a source"
    } else {
        "unchanged"
    }
}

struct CorrectionOutcome {
    payload: serde_json::Value,
    question_updates: Vec<(usize, String, Plan, EvalResult)>,
    key: Option<String>,
    repo: String,
    window: String,
}

fn correction(app: &mut App, id: String, exclude: bool) -> Json<serde_json::Value> {
    let uuid = match Uuid::parse_str(&id) {
        Ok(u) => u,
        Err(_) => return Json(serde_json::json!({"ok": false, "error": "bad fact id"})),
    };
    let before: Vec<EvalResult> = app.questions.iter().map(|q| evaluate(&q.plan, &app, true)).collect();
    let ok = if exclude { app.graph.retract(uuid) } else { app.graph.restore(uuid) };
    if !ok {
        return Json(serde_json::json!({"ok": false, "error": "no fact with this id in the ingested record"}));
    }
    let mut changed = 0;
    let mut lost_source = 0;
    let mut unchanged = 0;
    let mut per_question = Vec::new();
    let plans: Vec<Plan> = app.questions.iter().map(|q| q.plan.clone()).collect();
    let afters: Vec<EvalResult> = plans.iter().map(|p| evaluate(p, &*app, true)).collect();
    for (i, q) in app.questions.iter_mut().enumerate() {
        let after = afters[i].clone();
        let cls = classify(&before[i], &after);
        match cls {
            "changed" => changed += 1,
            "lost a source" => lost_source += 1,
            _ => unchanged += 1,
        }
        per_question.push(serde_json::json!({
            "question_id": q.id,
            "text": q.text,
            "classification": cls,
            "row_count_before": before[i].row_count,
            "row_count_after": after.row_count,
        }));
        q.eval = after;
    }
    let verb = if exclude { "excluded" } else { "restored" };
    let summary = format!("{changed} answer{} changed · {lost_source} lost a source · {unchanged} unchanged", if changed == 1 { "" } else { "s" });
    app.log.push(CorrectionEvent {
        action: verb.into(),
        fact_id: id.clone(),
        at_unix: now_unix(),
        summary: summary.clone(),
    });
    let fact_desc = app.graph.facts.iter().find(|f| f.id == uuid).map(|f| {
        match &f.kind {
            FactKind::CommitTouches { commit, component } => format!("{commit} → {component}"),
            other => format!("{other:?}"),
        }
    });
    Json(serde_json::json!({
        "ok": true,
        "action": verb,
        "fact_id": id,
        "fact": fact_desc,
        "changed": changed,
        "lost_source": lost_source,
        "unchanged": unchanged,
        "summary": summary,
        "per_question": per_question,
        "history_note": "the original events stay intact — exclusion never deletes, it re-derives",
    }))
}

/// After a correction lands, recompose affected answer text with Claude over the
/// re-derived rows — the answer updates in place while original events stay intact.
async fn recompose_after_correction(s: &Shared) {
    let (key, repo, window, jobs) = {
        let app = s.lock().unwrap();
        let key = match &app.anthropic_key { Some(k) => k.clone(), None => return };
        let window = format!("{}…{} ({} commits)", app.base, app.head, app.commits.len());
        let jobs: Vec<(String, String, EvalResult)> = app.questions.iter().map(|q| {
            (q.id.clone(), q.text.clone(), q.eval.clone())
        }).collect();
        (key, app.repo_label.clone(), window, jobs)
    };
    let mut handles = Vec::new();
    for (qid, text, eval_res) in jobs {
        let key = key.clone();
        let repo = repo.clone();
        let window = window.clone();
        handles.push(tokio::spawn(async move {
            let composed = claude_compose(&key, &text, &eval_res, &repo, &window).await;
            (qid, composed)
        }));
    }
    let mut results = Vec::new();
    for h in handles {
        if let Ok((qid, composed)) = h.await {
            results.push((qid, composed));
        }
    }
    let mut app = s.lock().unwrap();
    for (qid, text) in results.into_iter().filter_map(|(qid, o)| o.map(|t| (qid, t))) {
        if let Some(q) = app.questions.iter_mut().find(|q| q.id == qid) {
            q.answer_text = text;
        }
    }
}

async fn exclude(State(s): State<Shared>, Path(id): Path<String>) -> Json<serde_json::Value> {
    let out = {
        let mut app = s.lock().unwrap();
        correction(&mut app, id, true)
    };
    recompose_after_correction(&s).await;
    out
}

async fn restore(State(s): State<Shared>, Path(id): Path<String>) -> Json<serde_json::Value> {
    let out = {
        let mut app = s.lock().unwrap();
        correction(&mut app, id, false)
    };
    recompose_after_correction(&s).await;
    out
}

// ---------- state & listing ----------

async fn get_state(State(s): State<Shared>) -> Json<serde_json::Value> {
    let app = s.lock().unwrap();
    let facts: Vec<serde_json::Value> = app.graph.facts.iter().map(|f| fact_json(f)).collect();
    let questions: Vec<serde_json::Value> = app.questions.iter().map(|q| serde_json::json!({
        "id": q.id,
        "text": q.text,
        "interpretation": plan_description(&q.plan),
        "answer": q.answer_text,
        "rows": q.eval.rows,
        "row_count": q.eval.row_count,
        "support_count": q.eval.support_count,
    })).collect();
    Json(serde_json::json!({
        "repo": app.repo_label,
        "base": app.base,
        "head": app.head,
        "ingest_note": app.ingest_note,
        "commits": app.commits,
        "facts": facts,
        "live_facts": app.graph.live_facts().count(),
        "total_facts": app.graph.facts.len(),
        "questions": questions,
        "correction_log": app.log,
        "engine": if app.anthropic_key.is_some() { "claude-haiku-5-5" } else { "deterministic-template" },
    }))
}

fn fact_json(f: &Fact) -> serde_json::Value {
    let (detail, commit, component) = match &f.kind {
        FactKind::CommitTouches { commit, component } => (format!("{commit} touches {component}"), commit.clone(), component.clone()),
        FactKind::CiOutcome { run, commit, ok } => (format!("CI run {run} on {commit}: {}", if *ok { "passed" } else { "failed" }), commit.clone(), String::new()),
        other => (format!("{other:?}"), String::new(), String::new()),
    };
    serde_json::json!({
        "id": f.id,
        "kind": format!("{:?}", f.kind).split([' ', '(']).next().unwrap_or(""),
        "detail": detail,
        "commit": commit,
        "path": component,
        "receipt": f.receipt,
        "at": f.at.unix_timestamp(),
        "live": f.live,
    })
}

async fn list_facts(State(s): State<Shared>) -> Json<serde_json::Value> {
    let app = s.lock().unwrap();
    let facts: Vec<serde_json::Value> = app.graph.facts.iter().take(500).map(|f| fact_json(f)).collect();
    Json(serde_json::json!({ "live": app.graph.live_facts().count(), "total": app.graph.facts.len(), "facts": facts }))
}
