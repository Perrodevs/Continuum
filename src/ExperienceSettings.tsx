import { useEffect, useState, type ReactNode, type RefObject } from "react";
import { api } from "./api";
import type { ExperienceMode } from "./setupApi";
import { voiceModeAvailable } from "./featureAvailability";

export function ExperienceControls({ mode, busy, choose, openSetup, openHealth, selectRef }: {
  selectRef: RefObject<HTMLSelectElement | null>; mode: ExperienceMode; busy: boolean; choose: (mode: ExperienceMode) => void;
  openSetup: () => void; openHealth: () => void;
}) {
  return <section className="card stack" aria-label="Experience preferences">
    <label>Experience mode <select ref={selectRef} value={mode} disabled={busy} onChange={(event) => {
      choose(event.target.value === "advanced" ? "advanced" : "simple");
    }}>
      <option value="simple">Simple</option>
      <option value="advanced">Advanced</option>
    </select></label>
    <p className="subtle">{mode === "simple"
      ? `Chat, history and memory${voiceModeAvailable ? ", with optional voice" : ""}. Switch to Advanced to work with project folders, Agent and developer tools.`
      : "All developer tools and settings. Switching modes keeps your chats, preferences and projects."}</p>
    <div className="inline-actions wrap-actions">
      <button className="button" onClick={openSetup}>Open Setup Wizard</button>
      <button className="button" onClick={openHealth}>System Health</button>
    </div>
  </section>;
}

export function SimpleSettings({ controls, openModel, openVoice, openMemory }: {
  controls: ReactNode; openModel: () => void; openVoice?: () => void; openMemory: () => void;
}) {
  return <section className="panel setup-mode-settings" aria-labelledby="simple-settings-heading">
    <h1 id="simple-settings-heading" tabIndex={-1}>Settings</h1>
    <p className="panel-description subtle">Choose how you use Continuum.</p>
    {controls}
    <div className="card stack setup-mode-actions">
      <button className="button" onClick={openModel}>Choose a model</button>
      {openVoice && <button className="button" onClick={openVoice}>Voice Settings</button>}
      <button className="button" onClick={openMemory}>Open Memory Core</button>
    </div>
  </section>;
}

export function SimpleMemory({ changed }: { changed: () => void }) {
  const [enabled, setEnabled] = useState<boolean | null>(null);
  const [records, setRecords] = useState<Awaited<ReturnType<typeof api.memories>>>([]);
  const [query, setQuery] = useState("");
  const [review, setReview] = useState<number | null>(null);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [revision, setRevision] = useState(0);
  useEffect(() => {
    let current = true;
    setLoading(true);
    setError("");
    void Promise.all([api.automaticMemory(), api.memories(null, query)]).then(([on, list]) => {
      if (current) { setEnabled(on); setRecords(list); }
    }).catch(() => { if (current) setError("Continuum couldn’t read your memories. Try again."); })
      .finally(() => { if (current) setLoading(false); });
    return () => { current = false; };
  }, [query, revision]);

  async function update(work: () => Promise<unknown>, failure: string) {
    setBusy(true);
    setError("");
    try { await work(); setReview(null); setRevision((revision) => revision + 1); changed(); }
    catch { setError(failure); }
    finally { setBusy(false); }
  }

  return <section className="panel setup-mode-settings" aria-labelledby="simple-memory-heading">
    <h1 id="simple-memory-heading" tabIndex={-1}>Memory Core</h1>
    <p className="panel-description subtle">Review facts and preferences saved on this Mac and choose what Continuum can recall. Try asking it to remember something in Chat.</p>
    <section className="card stack">
      <label className="check-label"><input type="checkbox" checked={enabled ?? false} disabled={enabled === null || busy}
        onChange={(event) => {
          const value = event.target.checked;
          void update(() => api.setAutomaticMemory(value), "Continuum couldn’t save this memory preference. Try again.");
        }} /> Remember lasting facts automatically</label>
      <label>Search saved memories<input type="search" value={query} onChange={(event) => { setReview(null); setQuery(event.target.value); }} /></label>
    </section>
    {error && <p className="error-text" role="alert">{error}</p>}
    {loading && <p className="subtle" role="status">Loading memories…</p>}
    {!loading && !error && records.length === 0 && <p className="subtle">{query ? "No memories match your search." : "You have no saved memories yet."}</p>}
    <div className="records stack">{records.map((record) => <article className="card stack" key={record.id}>
      <p>{record.body}</p>
      <label className="check-label"><input type="checkbox" checked={record.recall_enabled} disabled={busy || loading}
        onChange={(event) => {
          const value = event.target.checked;
          void update(() => api.setMemoryRecall(null, record.id, value), "Continuum couldn’t change recall for this memory. Try again.");
        }} /> Allow recall in Chat</label>
      {review === record.id ? <div className="stack">
        <p className="subtle">This removes the saved memory. The original chat remains in your history.</p>
        <div className="inline-actions">
          <button className="button" disabled={busy} onClick={() => setReview(null)}>Keep memory</button>
          <button className="button danger" disabled={busy || loading} onClick={() =>
            void update(() => api.deleteMemory(null, record.id), "Continuum couldn’t delete this memory. Try again.")}>Confirm delete</button>
        </div>
      </div> : <button className="button self-start" disabled={busy || loading} onClick={() => setReview(record.id)}>Delete memory</button>}
    </article>)}</div>
  </section>;
}
