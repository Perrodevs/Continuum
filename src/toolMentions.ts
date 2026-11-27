export function activeMention(value: string, cursor: number) {
  const left = value.slice(0, cursor);
  const match = left.match(/(?:^|\s)@([a-zA-Z0-9_.:-]*)$/);
  if (!match) return null;
  return { query: match[1].toLowerCase(), start: cursor - match[1].length - 1, end: cursor };
}

export function insertMention(value: string, cursor: number, id: string) {
  const selected = activeMention(value, cursor);
  if (!selected) return { text: value, cursor };
  const right = value.slice(cursor).replace(/^[a-zA-Z0-9_.:-]*/, "");
  const prefix = value.slice(0, selected.start) + "@" + id + " ";
  return { text: prefix + right.replace(/^ /, ""), cursor: prefix.length };
}

export function mentionedIds(value: string) {
  return [...new Set(value.split(/\s+/).filter((word) => word.startsWith("@")).map((word) => word.slice(1)))];
}
