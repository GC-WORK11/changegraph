//! Sentry connector: error events become ErrorFirstSeen facts, linked to the
//! release that shipped them. The receipt is the event title + culprit line —
//! exact evidence, never a paraphrase.

use changegraph_core::{Fact, FactKind, Receipt};
use serde::Deserialize;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct SentryEvent {
    pub id: String,
    pub title: Option<String>,
    pub culprit: Option<String>,
    pub release: Option<String>,
    pub fingerprint: Option<Vec<String>>,
}

pub fn event_fact(ev: &SentryEvent) -> Fact {
    let release = ev.release.clone().unwrap_or_else(|| "unknown".into());
    let fp = ev.fingerprint.as_ref().and_then(|v| v.first()).cloned().unwrap_or_default();
    Fact {
        id: Uuid::new_v4(),
        kind: FactKind::ErrorFirstSeen {
            event: ev.id.clone(),
            release,
            fingerprint: fp,
        },
        receipt: Receipt {
            source: format!("sentry:event/{}", ev.id),
            quote: format!("{} — {}", ev.title.clone().unwrap_or_default(), ev.culprit.clone().unwrap_or_default()),
            start_offset: None,
            end_offset: None,
        },
        at: OffsetDateTime::now_utc(),
        live: true,
    }
}
