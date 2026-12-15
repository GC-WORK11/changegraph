//! changegraph-wasm: the graph engine compiled into the browser.
//! The visitor's own machine holds the graph — corrections compute locally,
//! instantly, with zero server roundtrip. That is the game-feel mandate.

use wasm_bindgen::prelude::*;
use changegraph_core::{ChangeGraph, Fact, FactKind, Receipt};
use time::OffsetDateTime;
use uuid::Uuid;

#[wasm_bindgen]
pub struct WasmGraph {
    inner: ChangeGraph,
}

#[wasm_bindgen]
impl WasmGraph {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self { inner: ChangeGraph::default() }
    }

    /// assert a fact from JSON: {kind_tag, fields..., receipt:{source,quote}, at_unix}
    #[wasm_bindgen]
    pub fn assert_json(&mut self, fact_json: &str) -> Result<String, JsError> {
        let v: serde_json::Value = serde_json::from_str(fact_json).map_err(|e| JsError::new(&e.to_string()))?;
        let kind = match v["kind"].as_str().unwrap_or("") {
            "commit_touches" => FactKind::CommitTouches {
                commit: v["commit"].as_str().unwrap_or("").into(),
                component: v["component"].as_str().unwrap_or("").into(),
            },
            "ci_outcome" => FactKind::CiOutcome {
                run: v["run"].as_str().unwrap_or("").into(),
                commit: v["commit"].as_str().unwrap_or("").into(),
                ok: v["ok"].as_bool().unwrap_or(false),
            },
            "deploy_ships" => FactKind::DeployShips {
                deploy: v["deploy"].as_str().unwrap_or("").into(),
                commit: v["commit"].as_str().unwrap_or("").into(),
                env: v["env"].as_str().unwrap_or("").into(),
            },
            "error_first_seen" => FactKind::ErrorFirstSeen {
                event: v["event"].as_str().unwrap_or("").into(),
                release: v["release"].as_str().unwrap_or("").into(),
                fingerprint: v["fingerprint"].as_str().unwrap_or("").into(),
            },
            "service_depends_on" => FactKind::ServiceDependsOn {
                from: v["from"].as_str().unwrap_or("").into(),
                to: v["to"].as_str().unwrap_or("").into(),
            },
            "external_incident" => FactKind::ExternalIncident {
                dependency: v["dependency"].as_str().unwrap_or("").into(),
                title: v["title"].as_str().unwrap_or("").into(),
            },
            other => return Err(JsError::new(&format!("unknown kind {other}"))),
        };
        let id = Uuid::new_v4();
        self.inner.assert(Fact {
            id,
            kind,
            receipt: Receipt {
                source: v["receipt_source"].as_str().unwrap_or("").into(),
                quote: v["receipt_quote"].as_str().unwrap_or("").into(),
                start_offset: v["start_offset"].as_u64().map(|x| x as u32),
                end_offset: v["end_offset"].as_u64().map(|x| x as u32),
            },
            at: OffsetDateTime::from_unix_timestamp(v["at_unix"].as_i64().unwrap_or(0)).unwrap_or(OffsetDateTime::UNIX_EPOCH),
            live: true,
        });
        Ok(id.to_string())
    }

    #[wasm_bindgen]
    pub fn retract(&mut self, id: &str) -> bool {
        Uuid::parse_str(id).map(|u| self.inner.retract(u)).unwrap_or(false)
    }

    #[wasm_bindgen]
    pub fn restore(&mut self, id: &str) -> bool {
        Uuid::parse_str(id).map(|u| self.inner.restore(u)).unwrap_or(false)
    }

    #[wasm_bindgen]
    pub fn live_count(&self) -> usize {
        self.inner.live_facts().count()
    }

    #[wasm_bindgen]
    pub fn total_count(&self) -> usize {
        self.inner.facts.len()
    }
}
