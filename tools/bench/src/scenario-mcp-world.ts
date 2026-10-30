import { mkdir } from "node:fs/promises";
import { join } from "node:path";

import { call, sendText } from "./bench-api.ts";
import { openChat, openProject } from "./bench-project-api.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { gitIn, withHomeServer } from "./bench-world.ts";
import { readHandle, type McpHandle } from "./scenario-mcp-client.ts";

export type McpWorld = {
  server: MarkhorServer;
  project: string;
  dataDir: string;
  /* live chat and its tool handle */
  lead(prompt: string): Promise<{ chat: string; handle: McpHandle }>;
};

export function withMcpWorld<T>(
  artifacts: Artifacts,
  use: (world: McpWorld) => Promise<T>,
): Promise<T> {
  return withHomeServer(
    artifacts,
    {
      async seed({ root, repo }) {
        const tokens = join(root, "tokens");

        await mkdir(tokens);
        await gitIn(repo, ["init", "-q", "-b", "main"]);
        await gitIn(repo, ["commit", "-q", "--allow-empty", "-m", "seed"]);

        return tokens;
      },
      env: (_dirs, tokens) => ({ MARKHOR_FAKE_MCP_DIR: tokens }),
    },
    async ({ server, repo, dataDir, seeded: tokens }) => {
      const project = await openProject(server, repo);

      await call(server, "POST", `/v1/projects/${project}/agent-tools`, { enabled: true });

      const lead = async (prompt: string) => {
        const chat = await openChat(server, project);

        await sendText(server, chat, prompt);

        return { chat, handle: await readHandle(tokens, chat) };
      };

      return use({ server, project, dataDir, lead });
    },
  );
}
