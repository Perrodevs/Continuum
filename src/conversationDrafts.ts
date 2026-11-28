import type { Mode } from "./api";
import type { SetStateAction } from "react";

export type ConversationDrafts = Partial<Record<Mode, ReadonlyMap<number | null, string>>>;

export function readDraft(drafts: ConversationDrafts, mode: Mode, session: number | null): string {
  return drafts[mode]?.get(session) ?? "";
}

export function writeDraft(
  drafts: ConversationDrafts,
  mode: Mode,
  session: number | null,
  update: SetStateAction<string>,
): ConversationDrafts {
  const current = readDraft(drafts, mode, session);
  const text = typeof update === "function" ? update(current) : update;
  if (text === current) return drafts;

  const next = new Map(drafts[mode]);
  if (text) next.set(session, text);
  else next.delete(session);
  return { ...drafts, [mode]: next };
}
