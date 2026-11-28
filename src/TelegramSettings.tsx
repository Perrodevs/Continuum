import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

type BotStatus = {
  phase: "stopped" | "connecting" | "listening" | "reconnecting" | "stopping" | "error";
  allow_stop: boolean;
  diagnostic: string | null;
};

const phases: Record<BotStatus["phase"], string> = {
  stopped: "Stopped", connecting: "Connecting", listening: "Listening",
  reconnecting: "Reconnecting", stopping: "Stopping", error: "Connection stopped",
};

export default function TelegramSettings() {
  const [user, setUser] = useState("");
  const [allowStop, setAllowStop] = useState(false);
  const [status, setStatus] = useState<BotStatus>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  useEffect(() => {
    let mounted = true;
    let timer = 0;
    async function refresh() {
      try {
        const value = await invoke<BotStatus>("telegram_status");
        if (mounted) setStatus(value);
      } catch {
        if (mounted) setStatus(undefined);
      } finally {
        if (mounted) timer = window.setTimeout(refresh, 1500);
      }
    }
    void refresh();
    return () => { mounted = false; window.clearTimeout(timer); };
  }, []);

  async function action(work: () => Promise<unknown>, success: string) {
    if (busy) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      await work();
      setStatus(await invoke<BotStatus>("telegram_status"));
      setNotice(success);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  const running = status && !["stopped", "error"].includes(status.phase);
  return <article className="card stack">
    <h2>Telegram</h2>
    <p className="subtle">Check whether Continuum is open and whether Chat is responding from one paired Telegram account. Continuum must be open on your Mac.</p>
    <p role="status">{status ? phases[status.phase] : "Status unavailable"}
      {running && <> · Remote cancellation {status.allow_stop ? "allowed" : "off"}</>}
    </p>
    {status?.diagnostic && <p role="status" className="error-text">{status.diagnostic}</p>}
    {error && <p role="alert" className="error-text">{error}</p>}
    {notice && <p role="status">{notice}</p>}
    {running ? <button type="button" className="button self-start" disabled={busy || status.phase === "stopping"}
      onClick={() => void action(() => invoke("telegram_stop"), "Stop requested.")}>Stop listening</button>
      : <>
        <label>Telegram user ID
          <input value={user} disabled={busy} onChange={event => setUser(event.target.value)} inputMode="numeric" maxLength={19} />
        </label>
        <button type="button" className="button self-start" disabled={busy || !/^[1-9][0-9]{0,18}$/.test(user)}
          onClick={() => void action(async () => { await invoke("telegram_pair", { userId: user }); setUser(""); },
            "Pairing saved in Keychain.")}>Pair with BotFather token</button>
        <label className="check-label"><input type="checkbox" checked={allowStop} disabled={busy}
          onChange={event => setAllowStop(event.target.checked)} />Allow /stopchat for this run</label>
        <div className="inline-actions wrap-actions">
          <button type="button" className="button" disabled={busy || !status} onClick={() => void action(
            async () => {
              await invoke("telegram_start", { allowStop });
              setAllowStop(false);
            }, "Starting Telegram."
          )}>Start listening</button>
          <button type="button" className="button" disabled={busy || !status} onClick={() => void action(
            () => invoke("telegram_forget"), "Local pairing removed."
          )}>Forget local pairing</button>
        </div>
      </>}
    <p className="subtle">Replies contain basic status only. Telegram receives the messages you send to your bot and its replies. Continuum stays disconnected after restart.</p>
  </article>;
}
