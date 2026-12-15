//! GitHub connector: CI run outcomes and release deploys become facts.
//! Webhook receiver lives in changegraph-api; this crate is the REST poller
//! and the payload-to-fact translator. Every fact carries the exact log
//! excerpt or check-run conclusion as its receipt.

use changegraph_core::{Fact, FactKind, Receipt};
use serde::Deserialize;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct WorkflowRun {
    pub id: u64,
    pub head_sha: String,
    pub conclusion: Option<String>,
    pub display_title: Option<String>,
    pub html_url: Option<String>,
}

/// Translate one workflow run into a CiOutcome fact with its receipt.
pub fn ci_fact(run: &WorkflowRun) -> Fact {
    let ok = matches!(run.conclusion.as_deref(), Some("success"));
    let title = run.display_title.clone().unwrap_or_default();
    Fact {
        id: Uuid::new_v4(),
        kind: FactKind::CiOutcome {
            run: run.id.to_string(),
            commit: run.head_sha[..8.min(run.head_sha.len())].to_string(),
            ok,
        },
        receipt: Receipt {
            source: format!("github:ci-run/{}", run.id),
            quote: format!("{} — conclusion: {}", title, run.conclusion.as_deref().unwrap_or("pending")),
            start_offset: None,
            end_offset: None,
        },
        at: OffsetDateTime::now_utc(),
        live: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failing_run_becomes_negative_fact() {
        let run = WorkflowRun {
            id: 42,
            head_sha: "deadbeefcafe".into(),
            conclusion: Some("failure".into()),
            display_title: Some("ci: test".into()),
            html_url: None,
        };
        let f = ci_fact(&run);
        match f.kind {
            FactKind::CiOutcome { ok, ref commit, .. } => {
                assert!(!ok);
                assert_eq!(commit, "deadbeef");
            }
            _ => panic!("wrong kind"),
        }
        assert!(f.receipt.quote.contains("failure"));
    }
}
