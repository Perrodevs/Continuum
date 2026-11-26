type Summary = {
  sqlite_ok: boolean;
  schema_ok?: boolean;
  fts_ok?: boolean | null;
  foreign_key_errors?: number;
  invalid_memory?: number;
  cross_scope_links?: number;
  invalid_references?: number;
  invalid_checkpoints?: number;
  invalid_compactions?: number;
};

export function storageLabel(report: Summary | null): string {
  if (!report) return "Awaiting check";
  if (!report.sqlite_ok || report.schema_ok === false) return "Storage check failed";
  const issues = [report.foreign_key_errors, report.invalid_memory, report.cross_scope_links,
    report.invalid_references, report.invalid_checkpoints, report.invalid_compactions];
  return report.fts_ok === false || issues.some((value) => (value ?? 0) > 0) ? "Review inconsistencies" : "Check passed";
}

export function tokenLabel(kind?: string): string {
  if (kind === "model_specific") return "Model tokenizer · estimated formatting";
  if (kind === "mixed") return "Model tokenizer with estimation fallback";
  return "Estimated";
}
