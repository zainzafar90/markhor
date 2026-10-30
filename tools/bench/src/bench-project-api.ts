import { call, uuidV7 } from "./bench-api.ts";
import type { MarkhorServer } from "./bench-server.ts";

export async function openProject(server: MarkhorServer, repo: string): Promise<string> {
  const project = uuidV7();

  await call(server, "POST", "/v1/projects/open", {
    project_id: project,
    path: repo,
    default_harness: "fake",
  });

  return project;
}

export async function openChat(server: MarkhorServer, project: string): Promise<string> {
  const chat = uuidV7();

  await call(server, "POST", "/v1/conversations", {
    conversation_id: chat,
    project_id: project,
    mode: "in_folder",
  });

  return chat;
}

/* a chat in a project opened on repo */
export async function openRepoChat(server: MarkhorServer, repo: string): Promise<string> {
  return openChat(server, await openProject(server, repo));
}
