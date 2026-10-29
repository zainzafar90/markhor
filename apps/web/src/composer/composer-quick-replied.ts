export function hasReplied(summary: { output_seq: number } | null): boolean {
  return summary !== null && summary.output_seq > 0;
}
