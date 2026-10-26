import { mkdir, realpath } from "node:fs/promises";
import { join } from "node:path";

import { call, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { seedRepo } from "./scenario-terminal-setup.ts";
import { startDev, type DevServer } from "./scenario-preview-dev.ts";

export type PreviewWorld = {
  server: ZenroServer;
  chat: string;
  dir: string;
  /* a dev server started with this chat's marker */
  dev: DevServer;
  /* more chats in the same project, for slots in other chats */
  moreChats(count: number): Promise<string[]>;
};

/* a release server, one chat and a marked dev server, all stopped afterwards */
export function withPreviewWorld<T>(
  artifacts: Artifacts,
  use: (world: PreviewWorld) => Promise<T>,
): Promise<T> {
  return withDataDir(async (scratch) => {
    const root = await realpath(scratch);
    const home = join(root, "home");
    const repo = join(home, "site");

    await seedRepo(repo);
    await mkdir(join(root, "data"));

    return withServer(
      artifacts,
      async (server) => {
        const project = await openProject(server, repo);
        const chat = await newChat(server, project);
        const dev = await startDev(root, chat);

        try {
          return await use({
            server,
            chat,
            dir: root,
            dev,
            moreChats: (count) => chatsIn(server, project, count),
          });
        } finally {
          await dev.stop();
        }
      },
      join(root, "data"),
      { HOME: home, SHELL: "/bin/sh" },
    );
  });
}

async function openProject(server: ZenroServer, repo: string): Promise<string> {
  const project = uuidV7();

  await call(server, "POST", "/v1/projects/open", {
    project_id: project,
    path: repo,
    default_harness: "fake",
  });

  return project;
}

async function newChat(server: ZenroServer, project: string): Promise<string> {
  const chat = uuidV7();

  await call(server, "POST", "/v1/conversations", {
    conversation_id: chat,
    project_id: project,
    mode: "in_folder",
  });

  return chat;
}

async function chatsIn(server: ZenroServer, project: string, count: number): Promise<string[]> {
  const chats: string[] = [];

  for (let each = 0; each < count; each += 1) {
    chats.push(await newChat(server, project));
  }

  return chats;
}
