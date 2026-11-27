export function goalControls(state: string, pendingTester: boolean, requiredRun: boolean, linkedRun: boolean) {
  return {
    canRun: state === "ready" && !(pendingTester && requiredRun && !linkedRun),
    canPause: state === "ready" || state === "queued" || state === "running",
    canResume: state === "paused" || state === "blocked" || state === "interrupted",
    canCancel: state !== "completed" && state !== "cancelled",
    canVerify: state === "awaiting_review",
  };
}
