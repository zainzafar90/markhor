import { execFile } from "node:child_process";
import { mkdir, realpath } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { call, sendText, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { readHandle, type McpHandle } from "./scenario-mcp-client.ts";

const run = promisify(execFile);

export type McpWorld = {
  server: ZenroServer;
  project: string;
  dataDir: string;
  /* a chat with a live run and its tool handle */
  lead(prompt: string): Promise<{ chat: string; handle: McpHandle }>;
};

async function initRepo(repo: string): Promise<void> {
  const git = (args: string[]) =>
    run("git", [
      "-C",
      repo,
      "-c",
      "user.name=Bench",
      "-c",
      "user.email=bench@zenro.invalid",
      ...args,
    ]);

  await git(["init", "-q", "-b", "main"]);
  await git(["commit", "-q", "--allow-empty", "-m", "seed"]);
}

export function withMcpWorld<T>(
  artifacts: Artifacts,
  use: (world: McpWorld) => Promise<T>,
): Promise<T> {
  return withDataDir(async (dir) => {
    const root = await realpath(dir);
    const home = join(root, "home");
    const repo = join(home, "site");
    const dataDir = join(root, "data");
    const tokens = join(root, "tokens");

    await mkdir(repo, { recursive: true });
    await mkdir(dataDir);
    await mkdir(tokens);
    await initRepo(repo);

    return withServer(
      artifacts,
      async (server) => {
        const project = uuidV7();

        await call(server, "POST", "/v1/projects/open", {
          project_id: project,
          path: repo,
          default_harness: "fake",
        });
        await call(server, "POST", `/v1/projects/${project}/agent-tools`, { enabled: true });

        const lead = async (prompt: string) => {
          const chat = uuidV7();

          await call(server, "POST", "/v1/conversations", {
            conversation_id: chat,
            project_id: project,
            mode: "in_folder",
          });
          await sendText(server, chat, prompt);

          return { chat, handle: await readHandle(tokens, chat) };
        };

        return use({ server, project, dataDir, lead });
      },
      dataDir,
      { HOME: home, ZENRO_FAKE_MCP_DIR: tokens },
    );
  });
}
