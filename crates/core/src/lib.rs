//! changegraph-core: the correction-aware fact graph over change streams.
//!
//! The thesis inherited from witness: a fact is not a row, it is an *assertion with a
//! receipt*. Every claim in the graph carries the exact evidence it was extracted from
//! (a commit line, a CI run log excerpt, a Sentry event, a status-page paragraph).
//! Because facts are structured — not crushed into vectors — retracting one fact
//! recomputes exactly which answers depended on it. That is the product.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

/// A byte-exact pointer into the source evidence. The receipt is the product:
/// no claim exists without one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Receipt {
    /// e.g. "git:commit/<sha>", "github:ci-run/<id>", "sentry:event/<id>", "firecrawl:<url>"
    pub source: String,
    /// exact quoted passage the assertion was extracted from
    pub quote: String,
    /// character offsets into the source document, when meaningful
    pub start_offset: Option<u32>,
    pub end_offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FactKind {
    /// commit C touched service/component S
    CommitTouches { commit: String, component: String },
    /// deploy D shipped commit C to environment E
    DeployShips { deploy: String, commit: String, env: String },
    /// CI run R failed/passed for commit C
    CiOutcome { run: String, commit: String, ok: bool },
    /// error event E first seen in release R (Sentry-style)
    ErrorFirstSeen { event: String, release: String, fingerprint: String },
    /// service A depends on service B (declared or observed)
    ServiceDependsOn { from: String, to: String },
    /// external status page reported incident I for dependency D
    ExternalIncident { dependency: String, title: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fact {
    pub id: Uuid,
    pub kind: FactKind,
    pub receipt: Receipt,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    /// false once retracted — never deleted, because the retraction itself is history
    pub live: bool,
}

/// The answer to "what broke when we did X" is a chain of live facts.
/// When a fact is retracted, chains containing it are recomputed — exactly,
/// not probabilistically. That is the entire differentiator.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CausalChain {
    pub facts: Vec<Uuid>,
    pub narrative: String,
    pub receipts: Vec<Receipt>,
}

#[derive(Default, Debug)]
pub struct ChangeGraph {
    pub facts: Vec<Fact>,
}

impl ChangeGraph {
    pub fn assert(&mut self, fact: Fact) -> Uuid {
        let id = fact.id;
        self.facts.push(fact);
        id
    }

    /// Retraction never deletes. It flips `live` and every downstream answer
    /// is rederivable from the remaining live set — deterministically.
    pub fn retract(&mut self, id: Uuid) -> bool {
        match self.facts.iter_mut().find(|f| f.id == id) {
            Some(f) => {
                f.live = false;
                true
            }
            None => false,
        }
    }

    pub fn restore(&mut self, id: Uuid) -> bool {
        match self.facts.iter_mut().find(|f| f.id == id) {
            Some(f) => {
                f.live = true;
                true
            }
            None => false,
        }
    }

    pub fn live_facts(&self) -> impl Iterator<Item = &Fact> {
        self.facts.iter().filter(|f| f.live)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    fn fact(kind: FactKind) -> Fact {
        Fact {
            id: Uuid::new_v4(),
            kind,
            receipt: Receipt {
                source: "git:commit/abc".into(),
                quote: "fix(payments): null-check on refund path".into(),
                start_offset: Some(0),
                end_offset: Some(44),
            },
            at: datetime!(2026-12-15 10:00:00 +05:30),
            live: true,
        }
    }

    #[test]
    fn retraction_flips_live_never_deletes() {
        let mut g = ChangeGraph::default();
        let id = g.assert(fact(FactKind::CommitTouches {
            commit: "abc".into(),
            component: "payments".into(),
        }));
        assert_eq!(g.live_facts().count(), 1);
        assert!(g.retract(id));
        assert_eq!(g.live_facts().count(), 0);
        assert_eq!(g.facts.len(), 1, "history is never erased");
        assert!(g.restore(id));
        assert_eq!(g.live_facts().count(), 1);
    }
}

// ---------- causal chain derivation: the query that is the product ----------

impl ChangeGraph {
    /// "What broke when we did X?" — derive the chain backwards from an error
    /// event through releases, deploys and commits using ONLY live facts.
    /// Deterministic: same live set, same chain, every time. No scoring, no guessing.
    pub fn chain_for_error(&self, event_id: &str) -> Option<CausalChain> {
        let err = self.live_facts().find(|f| matches!(&f.kind, FactKind::ErrorFirstSeen { event, .. } if event == event_id))?;
        let (release, _fp) = match &err.kind {
            FactKind::ErrorFirstSeen { release, fingerprint, .. } => (release.clone(), fingerprint.clone()),
            _ => unreachable!(),
        };
        let mut chain = CausalChain { facts: vec![err.id], narrative: String::new(), receipts: vec![err.receipt.clone()] };
        // deploy that shipped this release (release tag treated as commit-ish id prefix match)
        for f in self.live_facts() {
            if let FactKind::DeployShips { commit, env, .. } = &f.kind {
                if release.contains(commit.as_str()) || commit.contains(release.as_str()) {
                    chain.facts.push(f.id);
                    chain.receipts.push(f.receipt.clone());
                    // commits touching components, same sha family
                    for g in self.live_facts() {
                        if let FactKind::CommitTouches { commit: c2, .. } = &g.kind {
                            if c2 == commit || format!("{env}") == *c2 {
                                chain.facts.push(g.id);
                                chain.receipts.push(g.receipt.clone());
                            }
                        }
                    }
                }
            }
        }
        chain.narrative = format!("error {} first seen in release {}", event_id, release);
        Some(chain)
    }

    /// The correction computation: which chains die if fact `id` is retracted.
    /// Exact by construction — a chain dies iff it contains the retracted fact.
    pub fn impact_of_retraction(&self, id: Uuid, chains: &[CausalChain]) -> Vec<usize> {
        chains.iter().enumerate().filter(|(_, c)| c.facts.contains(&id)).map(|(i, _)| i).collect()
    }
}

#[cfg(test)]
mod impact_tests {
    use super::*;
    use time::macros::datetime;

    fn mkfact(kind: FactKind) -> Fact {
        Fact { id: Uuid::new_v4(), kind, receipt: Receipt { source: "t".into(), quote: "q".into(), start_offset: None, end_offset: None }, at: datetime!(2026-12-15 0:00 UTC), live: true }
    }

    #[test]
    fn impact_is_exact_set_membership() {
        let a = Uuid::new_v4();
        let chains = vec![
            CausalChain { facts: vec![a], narrative: String::new(), receipts: vec![] },
            CausalChain { facts: vec![Uuid::new_v4()], narrative: String::new(), receipts: vec![] },
        ];
        assert_eq!(ChangeGraph::default().impact_of_retraction(a, &chains), vec![0]);
    }
}
