import type { Harness } from "../contract/harness-contract.ts";

/* placeholder glyphs until real logos are approved */
export const MARK_PATHS: Record<Exclude<Harness, "pi">, { d: string; stroke: string }> = {
  claude: { d: "M8 1.5v13M1.5 8h13M3.4 3.4l9.2 9.2M12.6 3.4l-9.2 9.2", stroke: "#d97757" },
  codex: { d: "M8 1.5 13.6 4.75v6.5L8 14.5 2.4 11.25v-6.5z", stroke: "var(--text)" },
  opencode: { d: "M5.5 2.5h-2v11h2M10.5 2.5h2v11h-2", stroke: "var(--text-muted)" },
  acp: { d: "M6 1.5v4M10 1.5v4M4 5.5h8v3a4 4 0 0 1-8 0zM8 12.5v2", stroke: "var(--text-muted)" },
  fake: { d: "M3 3h10v10H3z", stroke: "var(--text-faint)" },
};
