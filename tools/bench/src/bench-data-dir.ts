import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

/* a fresh temp folder, removed afterwards */
export async function withDataDir<T>(use: (dir: string) => Promise<T>): Promise<T> {
  const dir = await mkdtemp(join(tmpdir(), "markhor-bench-"));

  try {
    return await use(dir);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}
