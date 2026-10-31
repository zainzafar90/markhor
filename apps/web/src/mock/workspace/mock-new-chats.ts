import type { ApiResult } from "../../api/markhor-api.ts";
import type { CreateConversation } from "../../contract/conversation/conversation-contract.ts";
import type {
  ProjectNewChats,
  SetProjectNewChats,
} from "../../contract/git/worktree-settings-contract.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { liveProject } from "./mock-workspace-state.ts";

export function getMockNewChats(
  journal: MockJournal,
  projectId: string,
): ApiResult<ProjectNewChats> {
  if (!liveProject(journal.workspace, projectId)) {
    return rejection(journal, "not_found", "project not found");
  }

  const saved = journal.workspace.newChats.get(projectId);

  return ok(200, {
    environment_id: journal.environmentId,
    project_id: projectId,
    start_in: saved?.start_in ?? "in_folder",
    base: saved?.base ?? null,
  });
}

export function setMockNewChats(
  journal: MockJournal,
  projectId: string,
  body: SetProjectNewChats,
): ApiResult<ProjectNewChats> {
  journal.workspace.newChats.set(projectId, body);

  return getMockNewChats(journal, projectId);
}

/* an explicit mode or base wins over the project's */
export function withMockNewChats(
  journal: MockJournal,
  body: CreateConversation,
): CreateConversation {
  const saved =
    body.project_id === null ? undefined : journal.workspace.newChats.get(body.project_id);

  if (saved === undefined || body.mode !== null || body.base !== undefined) {
    return body;
  }

  return saved.start_in === "worktree" && saved.base !== null
    ? { ...body, mode: saved.start_in, base: saved.base }
    : { ...body, mode: saved.start_in };
}
