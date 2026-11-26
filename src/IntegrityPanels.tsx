import { BackendDiagnostics } from "./ExecutionPanels";
import { useCallback, useEffect, useState, type ReactNode } from "react";
import { Activity, Archive, ShieldAlert } from "lucide-react";
import { api, type Backup, type IntegrityReport, type JournalEntry, type ModelConfig, type StorageState } from "./api";
import { storageLabel, tokenLabel } from "./integrityView";
import mark from "./mark.svg";

type Report = (reason: unknown) => void;

export function StorageBoundary({ children }: { children: ReactNode }) {
  const [storage, setStorage] = useState<StorageState | null>(null);
  const [error, setError] = useState("");
  const report = useCallback((reason: unknown) => setError(String(reason)), []);
  const load = useCallback(() => {
    setError("");
    void api.storageState().then(setStorage).catch(report);
  }, [report]);
  useEffect(load, [load]);
  if (storage?.available) return children;
  return <main className="recovery-layout">
    <header className="brand"><img src={mark} alt="" /><strong>Continuum</strong></header>
    {error && <div role="alert" className="alert">{error}<button className="button" onClick={load}>Retry startup check</button></div>}
    {!storage && !error && <p className="subtle">Checking local storage…</p>}
    {storage && <RecoveryTools storage={storage} report={report} restored={load} />}
  </main>;
}

export function RecoveryTools({ storage, restored, report }: { storage: StorageState; restored?: () => void; report: Report }) {
  const [history, setHistory] = useState<Backup[]>([]);
  const [candidate, setCandidate] = useState("");
  const [confirmed, setConfirmed] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState("");
  useEffect(() => { void api.backupHistory().then(setHistory).catch(report); }, [report]);
  async function perform(work: () => Promise<string>) {
    setBusy(true);
    try { setNotice(await work()); }
    catch (reason) { report(reason); }
    finally { setBusy(false); }
  }
  function restore(name: string | null) {
    const key = name ?? "new_database";
    if (confirmed !== key) { setConfirmed(key); return; }
    setConfirmed(null);
    void perform(async () => {
      await api.recoverPrimary(name);
      restored?.();
      return "Verified database opened.";
    });
  }
  return <div className="card stack recovery-card">
    <div className="inline-actions"><ShieldAlert size={20} /><h2>{storage.available ? "Recovery tools" : "Database recovery"}</h2></div>
    <p className="subtle">{storage.available
      ? "The database is open. Verify backups here or restore a backup in Settings."
      : storage.reason === "recovery_interrupted"
        ? "A replacement was interrupted. Choose a verified backup or create a new database with the existing files preserved."
        : "Continuum could not open the primary database. You can inspect backups and export diagnostics here."}</p>
    <label>Backup<select value={candidate} onChange={(event) => { setCandidate(event.target.value); setConfirmed(null); }}>
      <option value="">Choose a backup</option>
      {history.map((item) => <option value={item.name} key={item.name}>
        {item.kind} · {new Date(item.created_unix * 1000).toLocaleString()} · {item.schema ? `schema ${item.schema}` : "legacy"}
      </option>)}
    </select></label>
    <div className="inline-actions wrap-actions">
      <button className="button" disabled={busy} onClick={() => void perform(async () => {
        const newest = await api.latestVerifiedBackup();
        setCandidate(newest ?? ""); setConfirmed(null);
        return newest ? `Latest verified backup selected: ${newest}` : "No backup passed validation.";
      })}>Find latest verified backup</button>
      <button className="button" disabled={!candidate || busy} onClick={() => void perform(async () => {
        await api.validateBackup(candidate); return "Selected backup passed validation.";
      })}>Verify selected backup</button>
      {!storage.available && <>
        <button className="button accent" disabled={!candidate || busy} onClick={() => restore(candidate)}>
          {candidate && confirmed === candidate ? "Confirm backup restoration" : "Restore selected backup"}
        </button>
        <button className="button danger" disabled={busy} onClick={() => restore(null)}>
          {confirmed === "new_database" ? "Confirm new database" : "Create new database"}
        </button>
      </>}
      <button className="button" disabled={busy} onClick={() => void perform(api.exportDiagnostics)}>Export redacted diagnostics</button>
    </div>
    {confirmed && <p className="subtle">Continuum will preserve a copy of the original database and its SQLite sidecars before replacing them.</p>}
    {notice && <p role="status" className="subtle path">{notice}</p>}
  </div>;
}

export function IntegrityPanel({ config, report }: { config: ModelConfig; report: Report }) {
  const [health, setHealth] = useState<IntegrityReport | null>(null);
  const [operations, setOperations] = useState<JournalEntry[] | null>(null);
  const [latest, setLatest] = useState<string | null>();
  const [interval, setInterval] = useState(24);
  const [tokenizer, setTokenizer] = useState("");
  const [storage, setStorage] = useState<StorageState | null>(null);
  const [notice, setNotice] = useState("");
  const [busy, setBusy] = useState(false);
  const [showRecovery, setShowRecovery] = useState(false);
  useEffect(() => {
    void Promise.all([api.lastIntegrity(), api.integrityInterval(), api.storageState(), api.tokenizerStatus(config)])
      .then(([health, interval, storage, tokenizer]) => {
        setHealth(health); setInterval(interval); setStorage(storage); setTokenizer(tokenizer);
      }).catch(report);
  }, [config, report]);

  async function run(work: () => Promise<void>) {
    setBusy(true); setNotice("");
    try { await work(); } catch (reason) { report(reason); } finally { setBusy(false); }
  }

  const metrics = [
    ["Database health", storageLabel(health)], ["SQLite schema", health?.schema ?? "—"],
    ["Last check", health ? new Date(health.checked_unix * 1000).toLocaleString() : "—"],
    ["Memory records", health?.memory_records ?? "—"], ["Invalid memory records", health?.invalid_memory ?? "—"],
    ["Invalid / historical references", health ? `${health.invalid_references ?? "—"} / ${health.historical_references ?? "—"}` : "—"],
    ["FTS index", health?.fts_ok == null ? "Run full check" : health.fts_ok ? "Verified" : "Check failed"], ["Foreign-key violations", health?.foreign_key_errors ?? "—"], ["Cross-workspace links", health?.cross_scope_links ?? "—"],
    ["Invalid checkpoints", health?.invalid_checkpoints ?? "—"], ["Invalid compactions (full check)", health?.check === "full" ? health.invalid_compactions ?? "—" : "—"],
    ["Unfinished / interrupted operations", health ? `${health.unfinished_operations ?? "—"} / ${health.interrupted_operations ?? "—"}` : "—"],
    ["Tokenizer", config.model ? tokenLabel(tokenizer) : "No model selected"],
    ["Average input delta", health?.average_absolute_delta != null ? `${health.average_absolute_delta.toFixed(1)} tokens · ${health.counted_requests} requests` : "No provider comparisons"],
    ["Recovery readiness", latest ? "Verified copy available" : latest === null ? "No verified copy" : "Verify backup history"],
    ["Latest verified backup", latest ?? "—"],
  ];
  return <section className="panel">
    <h1>Memory Integrity</h1><p className="subtle panel-description">Storage diagnostics, tokenizer status and operation history.</p>
    <BackendDiagnostics />
    <div className="card integrity-metrics">{metrics.map(([label, value]) => <div key={label}><span className="subtle">{label}</span><strong>{value}</strong></div>)}</div>
    <div className="inline-actions wrap-actions records">
      <button className="button accent" disabled={busy} onClick={() => void run(async () => { setHealth(await api.health(true)); })}><Activity size={14} /> Run full integrity check</button>
      <button className="button" disabled={busy} onClick={() => void run(async () => { setHealth(await api.health(false)); })}>Quick check</button>
      <button className="button" disabled={busy} onClick={() => void run(async () => { setOperations(await api.journal()); })}>Inspect operation journal</button>
      <button className="button" disabled={busy} onClick={() => void run(async () => { setLatest(await api.latestVerifiedBackup()); })}>Verify backups</button>
      <button className="button" disabled={busy} onClick={() => void run(async () => {
        setNotice(await api.backup()); setLatest(await api.latestVerifiedBackup());
      })}><Archive size={14} /> Create backup</button>
      <button className="button" disabled={!storage || busy} onClick={() => setShowRecovery(!showRecovery)}>Recovery tools</button>
      <button className="button" disabled={busy} onClick={() => void run(async () => { setNotice(await api.exportDiagnostics()); })}>Export redacted diagnostics</button>
    </div>
    {notice && <p role="status" className="success path records">{notice}</p>}
    <form className="inline-actions wrap-actions records" onSubmit={(event) => {
      event.preventDefault(); void run(async () => { await api.setIntegrityInterval(interval); setNotice("Integrity interval saved."); });
    }}>
      <label>Quick integrity check every N hours (0 disables)<input type="number" min={0} max={720} required value={interval} onChange={(event) => setInterval(Number(event.target.value))} /></label>
      <button className="button" disabled={busy}>Save interval</button>
    </form>
    {operations && <div className="card stack records"><h2>Operation journal</h2>
      {operations.length === 0 && <p className="subtle">No operations recorded since the migration.</p>}
      {operations.map((entry) => <details key={entry.id}><summary>{entry.operation} · {entry.state} · {entry.created_at} UTC</summary>
        <p className="subtle">Workspace {entry.workspace_id ?? "—"} · Session {entry.session_id ?? "—"} · Checkpoint {entry.checkpoint_id ?? "—"}</p>
        <p className="subtle">Started {entry.started_at ?? "—"} · Finished {entry.completed_at ?? "—"} · Permission {entry.permission}</p>
        <p className="subtle">{entry.effect_verified ? "Effect verified" : "Effect not independently verified"} · {entry.error_code ?? entry.result_code ?? "—"}</p>
      </details>)}
    </div>}
    {showRecovery && storage && <div className="records"><RecoveryTools storage={storage} report={report} /></div>}
  </section>;
}
