import { useCallback, useEffect, useRef, useState } from 'react';

interface GhRepo { full_name: string; private: boolean; description: string; language?: string; stars?: number; pushed_at?: string }

const MOCK_REPOS: GhRepo[] = [
  { full_name: 'GC-WORK11/witness', private: false, description: 'Correction-aware graph memory — benchmarks, evidence, reproduction harness', language: 'Python', stars: 12, pushed_at: new Date(Date.now() - 2 * 3600e3).toISOString() },
  { full_name: 'GC-WORK11/changegraph', private: false, description: 'Search engine for software history — one timeline, receipts for every claim', language: 'Rust', stars: 4, pushed_at: new Date(Date.now() - 25 * 60e3).toISOString() },
  { full_name: 'GC-WORK11/govinda-journey', private: false, description: 'Interactive 3D portfolio walk-through with sequential island puzzles', language: 'TypeScript', stars: 7, pushed_at: new Date(Date.now() - 3 * 86400e3).toISOString() },
  { full_name: 'GC-WORK11/aether-demo', private: false, description: 'Client-side physics simulation and inverse-dynamics analysis', language: 'TypeScript', stars: 3, pushed_at: new Date(Date.now() - 6 * 86400e3).toISOString() },
];

function relativeTime(iso?: string): string {
  if (!iso) return '';
  const t = new Date(iso).getTime();
  if (isNaN(t)) return '';
  const sec = (Date.now() - t) / 1000;
  if (sec < 90) return 'just now';
  if (sec < 3600) return `${Math.round(sec / 60)}m ago`;
  if (sec < 86400) return `${Math.round(sec / 3600)}h ago`;
  return `${Math.round(sec / 86400)}d ago`;
}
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
  const [expandedFactId, setExpandedFactId] = useState<string | null>(null);
  const [streamedId, setStreamedId] = useState<string | null>(null);
  const [banner, setBanner] = useState<{ text: string; factId: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [guidance, setGuidance] = useState<string | null>(null);
  const [ghSession, setGhSession] = useState<string | null>(null);
  const [ghRepos, setGhRepos] = useState<GhRepo[] | null>(null);
  const [ghPickerDemo, setGhPickerDemo] = useState(false);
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
    if (!seedDemo && !looksLikeRepoInput(inputStr)) {
      setError(null);
      setGuidance('that reads like a question — first open a project history: paste a repository like owner/name, or tap Explore Witness below');
      return;
    }
    setGuidance(null);
    setBusy(true);
    setError(null);
    const r = await api('/v1/ingest', { input: inputStr, gh_session: ghSession });
    if (!r.ok) {
      setGuidance('we could not open that one — check the repository name, or tap Explore Witness for a ready-made history');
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

  const looksLikeRepoInput = (v: string): boolean =>
    v.includes('github.com') || /^[\w.-]+\/[\w.-]+(\s|$)/.test(v);

  const askQuestion = async () => {
    const q = question.trim();
    if (!q || busy) return;
    setBusy(true);
    const r = await api('/v1/ask', { question: q, save: true });
    await refresh();
    if (r && r.id) setStreamedId(r.id);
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

  useEffect(() => {
    const loadRepos = (sid: string) => {
      fetch('/v1/gh/repos', { headers: { 'x-gh-session': sid } })
        .then(r => r.json())
        .then(d => {
          if (d.ok) setGhRepos(d.repos);
          else { localStorage.removeItem('gh-session'); setGhSession(null); }
        })
        .catch(() => {});
    };
    const m = window.location.hash.match(/gh-session=([a-f0-9]+)/);
    if (m) {
      localStorage.setItem('gh-session', m[1]);
      setGhSession(m[1]);
      window.history.replaceState(null, '', window.location.pathname);
      loadRepos(m[1]);
    } else if (window.location.hash.includes('oauth-not-configured')) {
      window.history.replaceState(null, '', window.location.pathname);
      setGhPickerDemo(true);
      setGhRepos(MOCK_REPOS);
    } else {
      const stored = localStorage.getItem('gh-session');
      if (stored) {
        setGhSession(stored);
        loadRepos(stored);
      }
    }
  }, []);

  const disconnectGithub = () => {
    localStorage.removeItem('gh-session');
    setGhSession(null);
    setGhRepos(null);
  };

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
            {busy ? <span>reading project history…</span> : ghSession ? (
              <span className="gh-signedin">signed in with github · <button type="button" className="gh-disconnect" onClick={disconnectGithub}>disconnect</button></span>
            ) : <a href="/auth/github/login" style={{ textDecoration: 'none' }}>Connect private repo</a>}
          </div>
          {guidance && <div className="landing-links" role="status"><span className="soft-guidance">{guidance}</span></div>}
          {error && !guidance && <div className="landing-links" role="status"><span className="soft-guidance">{error}</span></div>}
          {ghRepos && ghRepos.length > 0 && (
            <div className="gh-cards-wrap">
              <div className="gh-cards-title">
                {ghPickerDemo
                  ? 'connect github to load your repositories — showing a preview'
                  : 'your repositories — pick one to read its history'}
              </div>
              <div className="gh-cards">
                {ghRepos.slice(0, 12).map((r, i) => (
                  <button key={r.full_name} type="button" className="gh-card" style={{ animationDelay: `${i * 70}ms` }}
                    onClick={() => { void ingest(`https://github.com/${r.full_name}`, false); }}>
                    <span className="gh-card-halo" aria-hidden="true" />
                    <span className="gh-card-top">
                      <span className="gh-card-name">{r.full_name.split('/')[1] || r.full_name}</span>
                      {r.private ? <span className="gh-card-lock">private</span> : null}
                    </span>
                    <span className="gh-card-owner">{r.full_name.split('/')[0]}</span>
                    {r.description ? <span className="gh-card-desc">{r.description}</span> : null}
                    <span className="gh-card-meta">
                      {r.language ? <span className="gh-card-lang">{r.language}</span> : null}
                      {typeof r.stars === 'number' ? <span className="gh-card-stars">★ {r.stars}</span> : null}
                      {r.pushed_at ? <span className="gh-card-time">{relativeTime(r.pushed_at)}</span> : null}
                    </span>
                  </button>
                ))}
              </div>
            </div>
          )}
        </main>
      </div>
    );
  }

  // ---- reading: the conversation ----
  const facts = state?.facts ?? [];
  const questions = state?.questions ?? [];

  const receiptFor = (sha: string, label: string): Fact | undefined =>
    facts.find(f => f.commit === sha && f.path === label);

  return (
    <div className="app conversation">
      <div className="texture-bg" aria-hidden="true" />
      <canvas ref={canvasRef} className="texture-canvas" aria-hidden="true" />
      <header className="topbar">
        <div className="brand">Changegraph</div>
        <nav className="topnav">
          <button type="button" onClick={() => setMode('landing')}>New search</button>
          <button type="button">Saved</button>
        </nav>
      </header>

      <main className="thread">
        <div className="thread-context">
          {state?.repo} · <span className="sha-inline">{state?.base}…{state?.head}</span> · {state?.ingest_note}
        </div>

        {questions.map((q, qi) => {
          const isStreamed = streamedId === q.id;
          return (
            <div className="turn" key={q.id} style={{ animationDelay: `${Math.min(qi, 3) * 120}ms` }}>
              <div className="turn-user">
                <span className="turn-user-text">{q.text}</span>
              </div>
              <div className={`turn-assistant${isStreamed ? ' streaming' : ''}`}>
                <p className="prose">{q.answer}</p>
                {q.rows.length === 0 && (
                  <p className="prose-empty">No remaining evidence for this answer in this investigation.</p>
                )}
                {q.rows.length > 0 && (
                  <div className="citations">
                    {q.rows.map(row => (
                      <div className="citation-line" key={row.label}>
                        <span className="cite-path">{row.label}</span>
                        <span className="cite-shas">
                          {row.support_commits.map(sc => {
                            const f = receiptFor(sc, row.label);
                            const dead = f && !f.live;
                            return (
                              <button
                                type="button"
                                key={sc}
                                className={`cite-sha${dead ? ' dead' : ''}${expandedFactId === f?.id ? ' open' : ''}`}
                                onClick={() => f && setExpandedFactId(expandedFactId === f.id ? null : f.id)}
                              >
                                {sc}
                              </button>
                            );
                          })}
                        </span>
                      </div>
                    ))}
                  </div>
                )}

                {/* inline expanding receipt */}
                {expandedFactId != null && (() => {
                  const f = facts.find(x => x.id === expandedFactId);
                  if (!f) return null;
                  const supportedHere = q.rows.some(r => r.support_fact_ids.includes(f.id));
                  if (!supportedHere) return null;
                  return (
                    <div className="receipt-inline">
                      <div className="receipt-head">
                        <span className="receipt-title">{f.detail}</span>
                        {!f.live && <span className="excluded-tag">excluded</span>}
                      </div>
                      <div className="receipt-quote">“{f.receipt.quote}”</div>
                      <div className="receipt-meta">
                        <span className="sha-inline">{f.receipt.source}</span>
                        <span>·</span>
                        <span>observed {fmtDate(f.at)} {fmtTime(f.at)} UTC</span>
                        <a href={`https://github.com/${state?.repo}/commit/${f.receipt.source.replace('git:commit/', '')}`} target="_blank" rel="noreferrer" className="receipt-gh">open on github ↗</a>
                      </div>
                      <div className="receipt-actions">
                        {f.live ? (
                          <button type="button" className="receipt-exclude" onClick={() => { void excludeFact(f.id); }}>
                            Exclude this link
                          </button>
                        ) : (
                          <button type="button" className="receipt-restore" onClick={() => { void restoreFact(f.id); }}>
                            Restore this link
                          </button>
                        )}
                        <button type="button" className="receipt-close" onClick={() => setExpandedFactId(null)}>Close</button>
                      </div>
                    </div>
                  );
                })()}

                <div className="engine-chip">
                  <span className="engine-dot" />
                  composed by {state?.engine} over verified graph rows
                </div>
              </div>
            </div>
          );
        })}

        {banner && (
          <div className="thread-note" role="status">
            <span className="thread-note-text">answer updated — {banner.text} · original events stay intact</span>
            <button type="button" className="thread-undo" onClick={() => restoreFact(banner.factId)}>undo</button>
          </div>
        )}

        {busy && (
          <div className="turn-assistant thinking">
            <span className="thinking-dot" /><span className="thinking-dot" /><span className="thinking-dot" />
          </div>
        )}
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
