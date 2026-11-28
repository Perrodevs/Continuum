import { useRef, useState } from "react";
import { setupApi, type SetupDependency, type SetupInventory, type SetupProgress } from "./setupApi";

export function useVoiceArtifactDownload(refresh: () => Promise<SetupInventory>) {
  const [progress, setProgress] = useState<SetupProgress>();
  const [operation, setOperation] = useState<"download" | "remove">();
  const busy = operation !== undefined;
  const [cancelling, setCancelling] = useState(false);
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");
  const action = useRef(false);
  const cancelRequested = useRef(false);

  async function run(sha256?: string) {
    if (action.current) return;
    action.current = true;
    cancelRequested.current = false;
    setOperation(sha256 ? "download" : "remove");
    setStatus("");
    setError("");
    setProgress(undefined);
    try {
      if (sha256) {
        await setupApi.installVoice(sha256, setProgress);
        setStatus("Voice model installed and verified.");
      } else {
        const removed = await setupApi.removeVoice();
        setStatus(removed ? "Optional voice model removed." : "No managed voice model was found.");
      }
    } catch (failure) {
      const message = String(failure);
      if (cancelRequested.current && /cancel/i.test(message)) setStatus("Download cancelled. You can restart it any time.");
      else setError(message);
    } finally {
      setProgress(undefined);
      try { await refresh(); } catch { /* The inventory displays its own refresh error. */ }
      action.current = false;
      setOperation(undefined);
      setCancelling(false);
    }
  }

  async function cancel() {
    setCancelling(true);
    cancelRequested.current = true;
    try {
      if (!await setupApi.cancelVoice()) setCancelling(false);
    } catch {
      setError("Continuum couldn’t request cancellation. Check the download status and try again.");
      setCancelling(false);
    }
  }

  return { progress, busy, operation, cancelling, status, error, run, cancel };
}

export default function SetupDownloads({ artifact, download, inspect }: {
  artifact?: SetupDependency; download: ReturnType<typeof useVoiceArtifactDownload>; inspect: () => void;
}) {
  const [review, setReview] = useState<"install" | "remove" | null>(null);
  const digest = artifact?.sha256;
  const size = artifact?.size_bytes;
  const canInstall = artifact?.status === "missing" && digest && size && artifact.source;
  const canRemove = artifact && ["verified", "verification_pending", "invalid", "corrupt"].includes(artifact.status);
  const { busy, operation, cancelling, status, error, progress } = download;
  return <section className="card stack dependency-download" aria-labelledby="voice-model-heading">
    <h3 id="voice-model-heading">Voice model</h3>
    <p className="subtle">Optional. The multilingual Whisper Base model enables offline dictation with the supported whisper.cpp runtime.</p>
    {!artifact && <button type="button" className="button self-start" onClick={inspect}>Check voice model</button>}
    {artifact && <p>{artifact.detail}</p>}
    {canInstall && review === null && <button className="button self-start" disabled={busy}
      onClick={() => setReview("install")}>Review voice download</button>}
    {canRemove && review === null && <button className="button self-start" disabled={busy}
      onClick={() => setReview("remove")}>Remove voice model…</button>}
    {review === "install" && canInstall && <div className="stack" aria-label="Review voice download">
      <p><strong>{artifact.name}</strong> · {(size / 1_048_576).toFixed(1)} MiB · {artifact.license ?? "License unconfirmed"}</p>
      <p className="subtle">Source Hugging Face · ggerganov/whisper.cpp</p>
      <details><summary>Source address and integrity</summary>
        <p className="path">{artifact.source}</p>
        <p className="path">SHA-256 {digest}</p>
      </details>
      <div className="inline-actions wrap-actions">
        <button className="button" onClick={() => setReview(null)}>Go back</button>
        <button className="button accent" disabled={busy} onClick={() => { setReview(null); void download.run(digest); }}>Download and verify</button>
      </div>
    </div>}
    {review === "remove" && canRemove && <div className="stack">
      <p>Offline dictation will need the model again. Voice settings and conversations are kept.</p>
      <div className="inline-actions">
        <button className="button" onClick={() => setReview(null)}>Keep model</button>
        <button className="button danger" disabled={busy} onClick={() => { setReview(null); void download.run(); }}>Confirm removal</button>
      </div>
    </div>}
    {busy && <div className="stack" aria-live="polite">
      <p>{cancelling ? "Cancelling download…" : progress ? "Receiving voice model…" : "Working on voice setup…"}</p>
      {progress && <progress max={progress.total_bytes} value={progress.received_bytes} aria-label="Voice download progress" />}
      {!status && operation === "download" && <button className="button self-start" disabled={cancelling} onClick={() => void download.cancel()}>Cancel download</button>}
    </div>}
    {status && <p role="status">{status}</p>}
    {error && <p className="error-text" role="alert">{error}</p>}
  </section>;
}
