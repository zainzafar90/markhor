import { execFile, spawn } from "node:child_process";
import { createWriteStream } from "node:fs";
import { mkdir } from "node:fs/promises";
import { dirname } from "node:path";
import { promisify } from "node:util";

const execFileAsync = promisify(execFile);
const GIT_TIMEOUT_MS = 10 * 60_000;
const TAIL_BYTES = 4_000;

export class GitError extends Error {}

export async function git(cwd: string, args: string[], env?: NodeJS.ProcessEnv): Promise<string> {
  try {
    const { stdout } = await execFileAsync("git", args, {
      cwd,
      env: { ...process.env, ...env },
      timeout: GIT_TIMEOUT_MS,
      maxBuffer: 512 * 1024 * 1024,
    });

    return stdout;
  } catch (error) {
    const stderr = error instanceof Error && "stderr" in error ? String(error.stderr) : "";

    throw new GitError(`git ${args.join(" ")} in ${cwd} failed: ${stderr.slice(-1_000) || error}`);
  }
}

export async function gitBuffer(cwd: string, args: string[]): Promise<Buffer> {
  try {
    const { stdout } = await execFileAsync("git", args, {
      cwd,
      encoding: "buffer",
      timeout: GIT_TIMEOUT_MS,
      maxBuffer: 512 * 1024 * 1024,
    });

    return stdout;
  } catch (error) {
    throw new GitError(`git ${args.join(" ")} in ${cwd} failed: ${String(error)}`);
  }
}

export type ShellResult =
  | { kind: "exited"; code: number; ms: number; tail: string }
  | { kind: "timeout"; ms: number; tail: string };

/* task commands come from reviewed task files */
export async function runShell(
  command: string,
  options: { cwd: string; env: NodeJS.ProcessEnv; timeoutMs: number; logPath: string },
): Promise<ShellResult> {
  await mkdir(dirname(options.logPath), { recursive: true });

  const log = createWriteStream(options.logPath, { flags: "a" });
  const started = Date.now();
  const child = spawn("bash", ["-c", command], {
    cwd: options.cwd,
    env: { ...process.env, ...options.env },
    stdio: ["ignore", "pipe", "pipe"],
    detached: true,
  });
  let tail = "";
  const keep = (chunk: Buffer) => {
    log.write(chunk);
    tail = (tail + chunk.toString()).slice(-TAIL_BYTES);
  };

  log.write(`$ ${command}\n`);
  child.stdout.on("data", keep);
  child.stderr.on("data", keep);

  let timedOut = false;
  const timer = setTimeout(() => {
    timedOut = true;

    if (child.pid !== undefined) {
      process.kill(-child.pid, "SIGKILL");
    }
  }, options.timeoutMs);

  const code = await new Promise<number>((resolve, reject) => {
    child.once("error", reject);
    child.once("close", (exit) => resolve(exit ?? -1));
  }).finally(() => clearTimeout(timer));

  await new Promise<void>((resolve) => log.end(resolve));

  const ms = Date.now() - started;

  return timedOut ? { kind: "timeout", ms, tail } : { kind: "exited", code, ms, tail };
}
