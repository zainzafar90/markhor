import { resolve } from "node:path";

export const REPO_ROOT = resolve(import.meta.dirname, "../../..");

/* exit 0 passed, 1 a gate failed, 2 broke */
export function runMain(name: string, main: () => Promise<number>): void {
  main().then(
    (code) => {
      process.exitCode = code;
    },
    (error: unknown) => {
      console.error(`${name} failed:`, error);
      process.exitCode = 2;
    },
  );
}
