export function contextLabel(agent: boolean): string {
  return agent ? "Agent conversation context" : "Chat context";
}

export function allocatedPlanTokens(budget: {estimated_input:number; output_reserved:number; safety_margin:number}): number {
  return budget.estimated_input + budget.output_reserved + budget.safety_margin;
}
