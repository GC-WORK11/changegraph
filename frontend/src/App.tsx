import { useCallback, useEffect, useRef, useState } from 'react';
import { paintTexture } from './texture';
import './styles.css';

const WITNESS_COMPARE =
  'https://github.com/GC-WORK11/witness/compare/166195b5e699457f9da2e26cb90bb4cdd985d16a...7eeaa8105699a496eba5cf3b4521a1dbd18ebb71';

interface CommitMeta {
  sha: string;
  sha8: string;
  time_unix: number;
  subject: string;
  files: string[];
}
interface EvalRow {
  label: string;
  support_fact_ids: string[];
  support_commits: string[];
}
interface Fact {
  id: string;
  kind: string;
  detail: string;
  commit: string;
  path: string;
  receipt: { source: string; quote: string; start_offset?: number; end_offset?: number };
  at: number;
  live: boolean;
}
interface Question {
  id: string;
  text: string;
  interpretation: string;
  answer: string;
  rows: EvalRow[];
  row_count: number;
  support_count: number;
}
interface State {
  repo: string;
  base: string;
  head: string;
  ingest_note: string;
  commits: CommitMeta[];
  facts: Fact[];
  questions: Question[];
  correction_log: { action: string; fact_id: string; at_unix: number; summary: string }[];
  engine: string;
}

async function api(path: string, body?: object): Promise<any> {
  const r = await fetch(path, body ? {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  } : undefined);
  return r.json();
}

function fmtTime(unix: number): string {
  const d = new Date(unix * 1000);
  return d.toISOString().slice(11, 16);
}
function fmtDate(unix: number): string {
  const d = new Date(unix * 1000);
  return d.toISOString().slice(0, 10);
}

function Magnifier() {
  return (
    <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
      <circle cx="11" cy="11" r="7" />
      <path d="m20 20-3.8-3.8" />
    </svg>
  );
}
function Arrow() {
  return (
    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
      <path d="M4 12h15" />
      <path d="m13 6 6 6-6 6" />
    </svg>
  );
}

export default function App() {
  const [mode, setMode] = useState<'landing' | 'reading'>('landing');
  const [input, setInput] = useState('');
  const [question, setQuestion] = useState('');
  const [state, setState] = useState<State | null>(null);
  const [busy, setBusy] = useState(false);
  const [selectedFact, setSelectedFact] = useState<Fact | null>(null);
  const [banner, setBanner] = useState<{ text: string; factId: string } | null>(null);
  const [selectedCommit, setSelectedCommit] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const askRef = useRef<HTMLInputElement>(null);

  const drawTexture = useCallback(() => {
    const cvs = canvasRef.current;
    if (!cvs) return;
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    cvs.width = window.innerWidth * dpr;
    cvs.height = window.innerHeight * dpr;
    const feather = mode === 'landing'
      ? {
          x: (cvs.width - Math.min(760, window.innerWidth - 48) * dpr) / 2,
          y: cvs.height * 0.2 + 100 * dpr,
          w: Math.min(760, window.innerWidth - 48) * dpr,
          h: 110 * dpr,
        }
      : undefined;
    if (mode === 'landing') {
      paintTexture(cvs, { bandCenter: 0.44, bandWidth: 0.22, edgeSoftness: 0.06, feather, cell: 9 * dpr, fontPx: 10 * dpr, alphaScale: 0.75, organic: true, rightHeavy: true });
    } else {
      paintTexture(cvs, { bandCenter: 0.5, bandWidth: 0.34, edgeSoftness: 0.05, cell: 8 * dpr, fontPx: 9 * dpr, alphaScale: 0.4, organic: true, rightHeavy: true });
    }
  }, [mode]);

  useEffect(() => {
    drawTexture();
    const onResize = () => drawTexture();
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, [drawTexture]);

  const refresh = useCallback(async () => {
    const st = await api('/v1/state');
    setState(st);
    return st;
  }, []);

  const ingest = async (inputStr: string, seedDemo: boolean) => {
    setBusy(true);
    setError(null);
    const r = await api('/v1/ingest', { input: inputStr });
    if (!r.ok) {
      setError(r.error || 'ingestion failed');
      setBusy(false);
      return;
    }
    if (seedDemo) {
      // seed the three investigation questions — real evaluations over the ingested record
      await api('/v1/ask', { question: 'Which files did these commits touch?', save: true });
      await api('/v1/ask', { question: 'Which files were touched by at least two distinct commits?', save: true });
      await api('/v1/ask', { question: 'Which commits touched apps/witness.js?', save: true });
    }
    await refresh();
    setMode('reading');
    setBusy(false);
    setTimeout(() => askRef.current?.focus(), 350);
  };

  const submitLanding = () => {
    const v = input.trim();
    if (!v) return;
    ingest(v, false);
  };

  const askQuestion = async () => {
    const q = question.trim();
    if (!q || busy) return;
    setBusy(true);
    await api('/v1/ask', { question: q, save: true });
    await refresh();
    setQuestion('');
    setBusy(false);
  };

  const excludeFact = async (factId: string) => {
    const r = await api(`/v1/facts/${factId}/exclude`, {});
    if (r.ok) {
      await refresh();
      setBanner({ text: r.summary, factId });
      const st = await api('/v1/state');
      setState(st);
      const f = st.facts.find((x: Fact) => x.id === factId);
      if (f) setSelectedFact({ ...f });
    }
  };

  const restoreFact = async (factId: string) => {
    const r = await api(`/v1/facts/${factId}/restore`, {});
    if (r.ok) {
      const st = await refresh();
      setBanner(null);
      const f = st.facts.find((x: Fact) => x.id === factId);
      if (f) setSelectedFact({ ...f });
    }
  };

  // keyboard: Escape closes inspector first
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && selectedFact) {
        setSelectedFact(null);
        e.stopPropagation();
      }
    };
    window.addEventListener('keydown', e => onKey(e as KeyboardEvent));
    return () => window.removeEventListener('keydown', e => onKey(e as KeyboardEvent));
  }, [selectedFact]);

  // ---- landing ----
  if (mode === 'landing') {
    return (
      <div className="app">
        <canvas ref={canvasRef} className="texture-canvas" aria-hidden="true" />
        <header className="topbar">
          <div className="brand">Changegraph</div>
          <nav className="topnav">
            <button type="button">Saved</button>
          </nav>
        </header>
        <main className="landing">
          <form
            className="composer"
            onSubmit={e => {
              e.preventDefault();
              submitLanding();
            }}
          >
            <span className="mag"><Magnifier /></span>
            <input
              ref={inputRef}
              value={input}
              onChange={e => setInput(e.target.value)}
              placeholder="Paste a GitHub repository or comparison"
              aria-label="Paste a GitHub repository or comparison"
              autoFocus
            />
            <button className="go" type="submit" aria-label="Open history" disabled={busy}>
              <Arrow />
            </button>
          </form>
          <div className="scope-row" aria-hidden="false">
            <button type="button" className="scope-pick" onClick={() => ingest(WITNESS_COMPARE, true)}>
              witness / public comparison <span className="chev">▾</span>
            </button>
            <button type="button" className="scope-pick">All time <span className="chev">▾</span></button>
          </div>
          <div className="landing-links">
            <a
              href="#"
              onClick={e => {
                e.preventDefault();
                ingest(WITNESS_COMPARE, true);
              }}
            >
              Explore Witness on GitHub
            </a>
            <span className="sep">·</span>
            <span>{busy ? 'reading project history…' : 'Connect private repo'}</span>
          </div>
          {error && <div className="landing-links" role="alert"><span style={{ color: '#8C3A2B' }}>{error}</span></div>}
        </main>
      </div>
    );
  }

  // ---- reading ----
  const commits = state?.commits ?? [];
  const t0 = commits[0]?.time_unix ?? 0;
  const t1 = commits[commits.length - 1]?.time_unix ?? 1;
  const span = Math.max(1, t1 - t0);
  const facts = state?.facts ?? [];

  return (
    <div className="app">
      <div className="texture-bg banded" aria-hidden="true" />
      <canvas ref={canvasRef} className="texture-canvas banded" aria-hidden="true" />
      <header className="topbar">
        <div className="brand">Changegraph</div>
        <nav className="topnav">
          <button type="button">History</button>
          <button type="button">Saved</button>
        </nav>
      </header>
      <main className="reading">
        <div className="reading-top">
          <span className="repo-name">{state?.repo}</span>
          <span className="dot">·</span>
          <span className="rev">{state?.base}…{state?.head}</span>
          <span className="dot">·</span>
          <span>{state?.ingest_note}</span>
          <span className="dot">·</span>
          <span className="okdot" style={{ color: '#2C6E63' }}>synced</span>
        </div>

        {/* history rail */}
        <div className="rail" role="list" aria-label="Commit timeline">
          <div className="rail-line" />
          {commits.map(c => {
            const x = 4 + ((c.time_unix - t0) / span) * 92;
            return (
              <div key={c.sha}>
                <button
                  type="button"
                  role="listitem"
                  className={`rail-point${selectedCommit === c.sha8 ? ' selected' : ''}`}
                  style={{ left: `${x}%` }}
                  onClick={() => setSelectedCommit(selectedCommit === c.sha8 ? null : c.sha8)}
                  aria-label={`commit ${c.sha8}: ${c.subject}`}
                >
                  <span className="pip" />
                </button>
                <span className="rail-label sha" style={{ left: `${x}%` }}>{c.sha8}</span>
                <span className="rail-label" style={{ left: `${x}%` }}>{fmtTime(c.time_unix)}</span>
              </div>
            );
          })}
        </div>

        {banner && (
          <div className="correction-banner" role="status">
            <span className="counts">{banner.text}</span>
            <span style={{ color: 'var(--muted)' }}>original events stay intact — the exclusion is itself history</span>
            <button type="button" className="undo-btn" onClick={() => restoreFact(banner.factId)}>
              Undo
            </button>
          </div>
        )}

        <div className="reading-cols">
          <section aria-label="Answers">
            {(state?.questions ?? []).map(q => (
              <article className="answer-block" key={q.id}>
                <div className="answer-q">
                  {q.text}
                  <span className="interp">{q.interpretation}</span>
                </div>
                <p className="answer-text">{q.answer}</p>
                {q.rows.length === 0 && (
                  <p className="empty-note">
                    No remaining evidence for this answer in this investigation.
                  </p>
                )}
                <div className="answer-rows">
                  {q.rows.map(row => {
                    const highlighted = selectedCommit != null && row.support_commits.includes(selectedCommit);
                    const liveFacts = row.support_fact_ids
                      .map(fid => facts.find(f => f.id === fid))
                      .filter(Boolean) as Fact[];
                    const liveCount = liveFacts.filter(f => f.live).length;
                    return (
                      <div className={`answer-row${highlighted ? ' row-highlight' : ''}`} key={row.label}>
                        <span className="path">{row.label}</span>
                        <span style={{ flex: 1 }} />
                        {row.support_commits.map(sc => {
                          const sf = liveFacts.find(f => f.commit === sc);
                          const dead = sf && !sf.live;
                          return (
                            <button
                              type="button"
                              key={sc}
                              className={dead ? 'suplost' : 'sup'}
                              style={{ background: 'none', border: 'none', cursor: 'pointer', font: 'inherit', padding: 0 }}
                              onClick={() => sf && setSelectedFact(sf)}
                              aria-label={`inspect receipt for ${sc}`}
                            >
                              {sc}
                            </button>
                          );
                        })}
                        <button
                          type="button"
                          className="inspect-link"
                          onClick={() => {
                            const f = liveFacts.find(x => x.live) ?? liveFacts[0];
                            if (f) setSelectedFact(f);
                          }}
                        >
                          Inspect {liveCount} source{liveCount === 1 ? '' : 's'}
                        </button>
                      </div>
                    );
                  })}
                </div>
                <div className="engine-note">
                  answer composed by <span className="eng">{state?.engine}</span> over verified graph rows
                </div>
              </article>
            ))}

            {(state?.correction_log?.length ?? 0) > 0 && (
              <div className="correction-log">
                <h4>Correction log</h4>
                {state!.correction_log.map((e, i) => (
                  <div className="entry" key={i}>
                    {e.action} {e.fact_id.slice(0, 8)} — {e.summary}
                  </div>
                ))}
              </div>
            )}
          </section>

          {/* evidence inspector */}
          <aside aria-label="Evidence inspector">
            {selectedFact ? (
              <div className="inspector">
                <h3>What does this prove?</h3>
                <div className="proves">
                  {selectedFact.detail}
                  {!selectedFact.live && <span className="excluded-tag">excluded</span>}
                </div>
                <div className="quote">“{selectedFact.receipt.quote}”</div>
                <div className="meta-row"><span>source</span><span className="v">{selectedFact.receipt.source}</span></div>
                <div className="meta-row"><span>commit</span><span className="v">{selectedFact.commit || '—'}</span></div>
                <div className="meta-row"><span>observed</span><span className="v">{fmtDate(selectedFact.at)} {fmtTime(selectedFact.at)} UTC</span></div>
                <div className="inspector-actions">
                  <a
                    href={`https://github.com/${state?.repo}/commit/${selectedFact.receipt.source.replace('git:commit/', '')}`}
                    target="_blank"
                    rel="noreferrer"
                  >
                    Open on GitHub ↗
                  </a>
                  <button type="button" onClick={() => navigator.clipboard.writeText(selectedFact.receipt.source)}>
                    Copy permalink
                  </button>
                  {selectedFact.live ? (
                    <button type="button" className="danger" onClick={() => excludeFact(selectedFact.id)}>
                      Exclude this link
                    </button>
                  ) : (
                    <button type="button" onClick={() => restoreFact(selectedFact.id)}>
                      Restore this link
                    </button>
                  )}
                  <button type="button" onClick={() => setSelectedFact(null)}>
                    Close
                  </button>
                </div>
              </div>
            ) : (
              <div className="inspector-placeholder">
                Select a receipt to inspect exactly what it proves — every claim here carries its source.
              </div>
            )}
          </aside>
        </div>
      </main>

      {/* docked question field */}
      <div className="dock">
        <form
          className="composer"
          onSubmit={e => {
            e.preventDefault();
            askQuestion();
          }}
        >
          <span className="mag"><Magnifier /></span>
          <input
            ref={askRef}
            value={question}
            onChange={e => setQuestion(e.target.value)}
            placeholder="Ask about this history"
            aria-label="Ask about this history"
          />
          <button className="go" type="submit" aria-label="Ask" disabled={busy}>
            <Arrow />
          </button>
        </form>
      </div>
    </div>
  );
}
