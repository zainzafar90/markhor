import type {
  CloneProject,
  ProjectReply,
  ReferenceDir,
  UpdateProject,
} from "../../contract/workspace/project-contract.ts";
import type { OkReply } from "../../contract/conversation/reply-contract.ts";
import type { ApiResult } from "../../api/api-result.ts";
import {
  cloneFolderName,
  cloneUrlProblem,
  displayNameProblem,
  folderNameProblem,
  hintProblem,
  MAX_REFERENCES,
} from "../../projects/project-rules.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { insertMockProject, projectOf } from "./mock-projects.ts";
import { isMockDir, relativeToHome, type MockProject } from "./mock-workspace-state.ts";
import { emitWorkspace } from "./mock-workspace-emit.ts";

export function cloneMockProject(
  journal: MockJournal,
  body: CloneProject,
): ApiResult<ProjectReply> {
  const urlProblem = cloneUrlProblem(body.url);
  const name = body.name ?? cloneFolderName(body.url);
  const nameProblem = folderNameProblem(name);
  const parent = body.parent_path ?? journal.workspace.projectsRoot;
  const path = `${parent}/${name}`;

  if (urlProblem !== null || nameProblem !== null) {
    return rejection(journal, "invalid", urlProblem ?? nameProblem ?? "invalid");
  }

  if (body.parent_path != null && relativeToHome(journal.workspace, parent) === null) {
    return rejection(journal, "path_outside_home", "path resolves outside the home folder");
  }

  if (body.parent_path != null && !isMockDir(journal.workspace, parent)) {
    return rejection(journal, "path_not_found", "no folder at that path");
  }

  if (!journal.workspace.projects.has(body.project_id) && isMockDir(journal.workspace, path)) {
    return rejection(journal, "path_exists", `${path} already exists`);
  }

  if (body.url.includes("missing")) {
    return rejection(journal, "git_failed", "git clone failed: repository not found");
  }

  return insertMockProject(journal, {
    project_id: body.project_id,
    name,
    path,
    default_harness: body.default_harness,
    isGitRepo: true,
    remoteUrl: body.url,
  });
}

function referenceProblem(
  journal: MockJournal,
  project: MockProject,
  references: readonly ReferenceDir[],
): ApiResult<never> | null {
  const { workspace } = journal;

  if (references.length > MAX_REFERENCES) {
    return rejection(journal, "invalid", `at most ${MAX_REFERENCES} reference folders`);
  }

  if (new Set(references.map((reference) => reference.path)).size !== references.length) {
    return rejection(journal, "invalid", "reference folders must be unique");
  }

  for (const reference of references) {
    const hint = reference.hint === null ? null : hintProblem(reference.hint);
    const inside = reference.path === project.path || reference.path.startsWith(`${project.path}/`);

    if (hint !== null || inside) {
      return rejection(journal, "invalid", hint ?? "a reference can't be the project folder");
    }

    if (relativeToHome(workspace, reference.path) === null) {
      return rejection(journal, "path_outside_home", `${reference.path} is outside home`);
    }

    if (!isMockDir(workspace, reference.path)) {
      return rejection(journal, "path_not_found", `no folder at ${reference.path}`);
    }
  }

  return null;
}

function defaultsUnchanged(project: MockProject, body: UpdateProject): boolean {
  return (
    (body.default_acp_agent === undefined ||
      (body.default_acp_agent ?? undefined) === project.default_acp_agent) &&
    (body.default_account_id === undefined ||
      (body.default_account_id ?? undefined) === project.default_account_id)
  );
}

function applyDefaults(project: MockProject, body: UpdateProject): void {
  if (body.default_acp_agent !== undefined) {
    project.default_acp_agent = body.default_acp_agent ?? undefined;
  }

  if (body.default_account_id !== undefined) {
    project.default_account_id = body.default_account_id ?? undefined;
  }
}

function unchanged(project: MockProject, body: UpdateProject): boolean {
  return (
    defaultsUnchanged(project, body) &&
    (body.name === null || body.name === project.name) &&
    (body.default_harness === null || body.default_harness === project.default_harness) &&
    (body.references === null ||
      JSON.stringify(body.references) === JSON.stringify(project.references))
  );
}

export function updateMockProject(
  journal: MockJournal,
  projectId: string,
  body: UpdateProject,
): ApiResult<ProjectReply> {
  const project = journal.workspace.projects.get(projectId);

  if (!project || project.removedAt !== null) {
    return rejection(journal, "not_found", "unknown project");
  }

  if (
    body.name === null &&
    body.default_harness === null &&
    body.references === null &&
    defaultsUnchanged(project, body)
  ) {
    return rejection(journal, "invalid", "nothing to update");
  }

  const nameProblem = body.name === null ? null : displayNameProblem(body.name);

  if (nameProblem !== null) {
    return rejection(journal, "invalid", nameProblem);
  }

  if (body.default_harness !== null && !journal.harnesses.includes(body.default_harness)) {
    return rejection(journal, "unsupported", `harness ${body.default_harness} is not enabled`);
  }

  const references =
    body.references === null ? null : referenceProblem(journal, project, body.references);

  if (references !== null) {
    return references;
  }

  if (unchanged(project, body)) {
    return ok(200, {
      environment_id: journal.environmentId,
      replayed: true,
      project: projectOf(project),
    });
  }

  project.name = body.name ?? project.name;
  project.default_harness = body.default_harness ?? project.default_harness;
  project.references = body.references ?? project.references;
  applyDefaults(project, body);
  emitWorkspace(journal, null, { type: "project.updated", data: projectOf(project) });

  return ok(200, {
    environment_id: journal.environmentId,
    replayed: false,
    project: projectOf(project),
  });
}

/* removes the record only, never the folder */
export function removeMockProject(journal: MockJournal, projectId: string): ApiResult<OkReply> {
  const { workspace } = journal;
  const project = workspace.projects.get(projectId);

  if (!project) {
    return rejection(journal, "not_found", "unknown project");
  }

  if (project.removedAt !== null) {
    return ok(200, { environment_id: journal.environmentId });
  }

  const openChats = [...journal.conversations.values()].filter(
    (conversation) => conversation.projectId === projectId && conversation.archivedAt === null,
  ).length;
  const liveWorktrees = [...workspace.worktrees.values()].filter(
    (worktree) => worktree.project_id === projectId && worktree.state !== "removed",
  ).length;

  if (openChats > 0 || liveWorktrees > 0) {
    return rejection(
      journal,
      "project_not_empty",
      `${openChats} open chats and ${liveWorktrees} worktrees still use this project`,
    );
  }

  project.removedAt = new Date().toISOString();
  emitWorkspace(journal, null, { type: "project.removed", data: { project_id: projectId } });

  return ok(200, { environment_id: journal.environmentId });
}
