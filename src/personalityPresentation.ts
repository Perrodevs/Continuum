type Tone = { traits: { warmth: number; verbosity: number } };

export function describeProgress(state: string, subject: "Plan" | "Goal", tone?: Tone): string {
  const label = state.replaceAll("_", " ");
  if (!tone || tone.traits.verbosity < 33) return label;
  if (state === "failed") return `${subject} failed. ${tone.traits.warmth > 66 ? "Review the recorded issue before trying again." : "See the recorded issue."}`;
  if (state === "interrupted") return `${subject} interrupted. Review the saved checkpoint.`;
  if (state === "paused") return `${subject} paused. Resume when you are ready.`;
  return label;
}
