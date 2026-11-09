type Compared = { rows: readonly { verdict: string }[]; failures: readonly string[] };

/* a failed group yields no rows */
export function exitCodeOf({ rows, failures }: Compared): 0 | 1 {
  return failures.length > 0 || rows.some((row) => row.verdict === "fail") ? 1 : 0;
}
