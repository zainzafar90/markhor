import { execFile } from "node:child_process";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";

const run = promisify(execFile);

export type SessionsResult = {
  sessions: number;
  big_mb: number;
  seed_ms: number;
  claude_ms: number[];
  claude_rows: number;
  codex_ms: number[];
  codex_rows: number;
  codex_no_match_ms: number[];
  import_ms: number;
  rss_before_kib: number;
  rss_peak_kib: number;
};

function numbers(value: unknown, key: string): number[] {
  if (!Array.isArray(value)) {
    throw new Error(`bench-sessions: ${key} is not a list`);
  }

  return value.map(Number);
}

function readResult(text: string): SessionsResult {
  const parsed: unknown = JSON.parse(text);

  if (typeof parsed !== "object" || parsed === null) {
    throw new Error(`bench-sessions printed no object: ${text}`);
  }

  const get = (key: string): unknown => Reflect.get(parsed, key);

  return {
    sessions: Number(get("sessions")),
    big_mb: Number(get("big_mb")),
    seed_ms: Number(get("seed_ms")),
    claude_ms: numbers(get("claude_ms"), "claude_ms"),
    claude_rows: Number(get("claude_rows")),
    codex_ms: numbers(get("codex_ms"), "codex_ms"),
    codex_rows: Number(get("codex_rows")),
    codex_no_match_ms: numbers(get("codex_no_match_ms"), "codex_no_match_ms"),
    import_ms: Number(get("import_ms")),
    rss_before_kib: Number(get("rss_before_kib")),
    rss_peak_kib: Number(get("rss_peak_kib")),
  };
}

/* S15: fixture tree, then list and import through a server */
export async function runSessions(binary: string, sessions: number): Promise<SessionsResult> {
  const dir = await mkdtemp(join(tmpdir(), "zenro-sessions-"));

  try {
    const { stdout } = await run(binary, ["--dir", dir, "--sessions", String(sessions)], {
      timeout: 600_000,
      maxBuffer: 1 << 20,
    });

    return readResult(stdout.trim());
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}
