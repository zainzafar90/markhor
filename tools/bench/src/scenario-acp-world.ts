import { existsSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import type { Artifacts } from "./bench-server.ts";
import { gitIn, withHomeServer, type HomeWorld } from "./bench-world.ts";

const STUB = fileURLToPath(new URL("../../../target/release/examples/acp-stub", import.meta.url));

/* the stub answers at once, or after 25 s */
const AGENTS = ["quick", "hold"] as const;

async function writeAgents(dataDir: string): Promise<void> {
  if (!existsSync(STUB)) {
    throw new Error(
      `missing ${STUB}; run: cargo build --release -p markhor-adapter-acp --example acp-stub`,
    );
  }

  const agents = AGENTS.map((id) => ({
    id,
    label: id,
    command: STUB,
    args: [id],
    env_allow: [],
  }));

  await writeFile(join(dataDir, "acp-agents.json"), JSON.stringify({ agents }), { mode: 0o600 });
}

export type AcpWorld = HomeWorld<null>;

/* a real release server with two configured ACP agents */
export function withAcpWorld<T>(
  artifacts: Artifacts,
  use: (world: AcpWorld) => Promise<T>,
): Promise<T> {
  return withHomeServer(
    artifacts,
    {
      async seed({ repo, dataDir }) {
        await mkdir(repo, { recursive: true });
        await gitIn(repo, ["init", "-q", "-b", "main"]);
        await writeAgents(dataDir);

        return null;
      },
    },
    use,
  );
}
