import { openChat, openProject } from "./bench-project-api.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { seedReadmeRepo, withHomeServer } from "./bench-world.ts";
import { startDev, type DevServer } from "./scenario-preview-dev.ts";

export type PreviewWorld = {
  server: MarkhorServer;
  chat: string;
  dir: string;
  dev: DevServer;
  moreChats(count: number): Promise<string[]>;
};

async function chatsIn(server: MarkhorServer, project: string, count: number): Promise<string[]> {
  const chats: string[] = [];

  for (let each = 0; each < count; each += 1) {
    chats.push(await openChat(server, project));
  }

  return chats;
}

export function withPreviewWorld<T>(
  artifacts: Artifacts,
  use: (world: PreviewWorld) => Promise<T>,
): Promise<T> {
  return withHomeServer(
    artifacts,
    {
      seed: ({ repo }) => seedReadmeRepo(repo),
      env: () => ({ SHELL: "/bin/sh" }),
    },
    async ({ server, repo, root }) => {
      const project = await openProject(server, repo);
      const chat = await openChat(server, project);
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
  );
}
