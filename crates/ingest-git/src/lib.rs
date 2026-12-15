//! Ingest a git repository's history into the change graph.
//! Every commit becomes CommitTouches facts per touched component,
//! each carrying the commit message as its receipt.

use changegraph_core::{ChangeGraph, Fact, FactKind, Receipt};
use git2::Repository;
use thiserror::Error;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum IngestError {
    #[error("git error: {0}")]
    Git(#[from] git2::Error),
    #[error("time conversion out of range")]
    TimeRange,
}

/// Infer a component name from a file path: first two segments for deep trees,
/// crate name for rust workspaces, top-level dir otherwise.
pub fn component_of(path: &str) -> String {
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match segs.len() {
        0 => "root".into(),
        1 => "root".into(),
        2 => segs[0].into(),
        _ => format!("{}/{}", segs[0], segs[1]),
    }
}

pub fn ingest_repo(repo_path: &str, graph: &mut ChangeGraph, max_commits: usize) -> Result<usize, IngestError> {
    let repo = Repository::open(repo_path)?;
    let mut revwalk = repo.revwalk()?;
    revwalk.push_head()?;
    revwalk.set_sorting(git2::Sort::TIME)?;
    let mut count = 0;
    for oid in revwalk.take(max_commits) {
        let oid = oid?;
        let commit = repo.find_commit(oid)?;
        let tree = commit.tree()?;
        let parent_tree = commit.parent(0).ok().map(|p| p.tree()).transpose()?;
        let diff = repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None)?;
        let message = commit.message().unwrap_or("").to_string();
        let sha = oid.to_string();
        let when = OffsetDateTime::from_unix_timestamp(commit.time().seconds()).map_err(|_| IngestError::TimeRange)?;
        let mut components = std::collections::BTreeSet::new();
        diff.foreach(
            &mut |delta, _| {
                if let Some(p) = delta.new_file().path().and_then(|p| p.to_str()) {
                    components.insert(component_of(p));
                }
                true
            },
            None, None, None,
        )?;
        for comp in components {
            let first_line = message.lines().next().unwrap_or("").to_string();
            graph.assert(Fact {
                id: Uuid::new_v4(),
                kind: FactKind::CommitTouches { commit: sha[..8.min(sha.len())].into(), component: comp },
                receipt: Receipt {
                    source: format!("git:commit/{sha}"),
                    quote: first_line.clone(),
                    start_offset: Some(0),
                    end_offset: Some(first_line.len() as u32),
                },
                at: when,
                live: true,
            });
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_inference() {
        assert_eq!(component_of("crates/core/src/lib.rs"), "crates/core");
        assert_eq!(component_of("src/main.rs"), "src");
        assert_eq!(component_of("README.md"), "root");
    }
}

/// Commit metadata captured during range ingestion, ordered oldest-first.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CommitMeta {
    pub sha: String,
    pub sha8: String,
    pub time_unix: i64,
    pub subject: String,
    pub files: Vec<String>,
}

/// Ingest a commit range base..head (base exclusive, head inclusive — compare semantics).
/// Emits one CommitTouches fact per (commit, file) pair so file-level questions are
/// exactly answerable. Returns commit metadata oldest-first.
pub fn ingest_range(repo_path: &str, base: &str, head: &str, graph: &mut ChangeGraph) -> Result<Vec<CommitMeta>, IngestError> {
    let repo = Repository::open(repo_path)?;
    let base_oid = repo.revparse_single(base)?.id();
    let head_oid = repo.revparse_single(head)?.id();
    let mut revwalk = repo.revwalk()?;
    revwalk.push(head_oid)?;
    revwalk.hide(base_oid)?;
    revwalk.set_sorting(git2::Sort::TIME | git2::Sort::REVERSE)?;
    let mut metas = Vec::new();
    for oid in revwalk {
        let oid = oid?;
        if oid == base_oid { continue; }
        // skip commits not descended from base in this window: rely on revwalk hide for correctness
        let commit = repo.find_commit(oid)?;
        let tree = commit.tree()?;
        let parent_tree = commit.parent(0).ok().map(|p| p.tree()).transpose()?;
        let diff = repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None)?;
        let sha = oid.to_string();
        let sha8 = sha[..8.min(sha.len())].to_string();
        let subject = commit.message().unwrap_or("").lines().next().unwrap_or("").to_string();
        let when_unix = commit.time().seconds();
        let when = OffsetDateTime::from_unix_timestamp(when_unix).map_err(|_| IngestError::TimeRange)?;
        let mut files = Vec::new();
        diff.foreach(
            &mut |delta, _| {
                if let Some(p) = delta.new_file().path().and_then(|p| p.to_str()) {
                    files.push(p.to_string());
                }
                true
            },
            None, None, None,
        )?;
        files.sort();
        for f in &files {
            graph.assert(Fact {
                id: Uuid::new_v4(),
                kind: FactKind::CommitTouches { commit: sha8.clone(), component: f.clone() },
                receipt: Receipt {
                    source: format!("git:commit/{sha}"),
                    quote: format!("{} — touches {}", subject, f),
                    start_offset: Some(0),
                    end_offset: Some(subject.len() as u32),
                },
                at: when,
                live: true,
            });
        }
        metas.push(CommitMeta { sha, sha8, time_unix: when_unix, subject, files });
    }
    Ok(metas)
}
