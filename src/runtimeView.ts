const activeStates = ["preparing", "starting", "running", "stopping"];

export function canCancelCommand(state: string) {
  return activeStates.includes(state);
}

export function terminalLabel(states: string[], available?: boolean, unavailable = false) {
  const active = states.find(canCancelCommand);
  if (active) return active.replaceAll("_", " ");
  if (unavailable) return "Status unavailable";
  if (available === undefined) return "Checking runtime";
  return available ? "Alpine offline" : "Setup required";
}

export function profileLabel(enabled: boolean, available: boolean) {
  return enabled ? (available ? "Integrity verified" : "Unavailable") : "Disabled";
}

export function mayReviewReport(state: string, cleanup: string) {
  return cleanup === "verified" && (state === "completed" || state === "failed");
}

export function mayApproveCommand(act: boolean, busy: boolean, running: boolean) {
  return act && !busy && !running;
}
