import type { Harness } from "../../contract/agent/harness-contract.ts";
import type {
  Project,
  ProjectList,
  ProjectReply,
} from "../../contract/workspace/project-contract.ts";
import type { ApiResult } from "../../api/api-result.ts";
import { baseName, displayNameProblem, folderNameProblem } from "../../projects/project-rules.ts";
import { nowIso, type MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { nextCursor, pageWindow, type MockPageQuery } from "./mock-browse.ts";
import { addMockDir, isMockDir, relativeToHome, type MockProject } from "./mock-workspace-state.ts";
import { emitWorkspace } from "./mock-workspace-emit.ts";

type NewProject = {
  project_id: string;
  name: string;
  path: string;
  default_harness: Harness | null;
  isGitRepo: boolean;
  remoteUrl: string | null;
};

export function projectOf(project: MockProject): Project {
  return {
    project_id: project.project_id,
    name: project.name,
    path: project.path,
    default_harness: project.default_harness,
    ...(project.default_acp_agent === undefined
      ? {}
      : { default_acp_agent: project.default_acp_agent }),
    ...(project.default_account_id === undefined
      ? {}
      : { default_account_id: project.default_account_id }),
    references: project.references,
    created_at: project.created_at,
    last_active_at: project.last_active_at,
  };
}

function byActivity(left: MockProject, right: MockProject): number {
  return (
    right.last_active_at.localeCompare(left.last_active_at) ||
    right.project_id.localeCompare(left.project_id)
  );
}

export function listMockProjects(
  journal: MockJournal,
  query: MockPageQuery,
): ApiResult<ProjectList> {
  const window = pageWindow(journal, query, { limit: 50, max: 200 });

  if ("kind" in window) {
    return window;
  }

  const needle = query.q.toLowerCase();
  const live = [...journal.workspace.projects.values()]
    .filter((project) => project.removedAt === null)
    .filter((project) => project.name.toLowerCase().includes(needle))
    .toSorted(byActivity);

  return ok(200, {
    environment_id: journal.environmentId,
    projects: live.slice(window.start, window.start + window.limit).map(projectOf),
    next_cursor: nextCursor(window, live.length),
  });
}

function reply(journal: MockJournal, project: MockProject, replayed: boolean): ProjectReply {
  return { environment_id: journal.environmentId, replayed, project: projectOf(project) };
}

function harnessProblem(journal: MockJournal, harness: Harness | null): string | null {
  if (harness === null || journal.harnesses.includes(harness)) {
    return null;
  }

  return `harness ${harness} is not enabled`;
}

/* same id and body replays; other body conflicts */
export function insertMockProject(journal: MockJournal, body: NewProject): ApiResult<ProjectReply> {
  const { workspace } = journal;
  const existing = workspace.projects.get(body.project_id);

  if (existing) {
    const same = existing.path === body.path && existing.name === body.name;

    return same
      ? ok(200, reply(journal, existing, true))
      : rejection(journal, "project_id_conflict", "project_id was used with a different body");
  }

  const harness = harnessProblem(journal, body.default_harness);

  if (harness !== null) {
    return rejection(journal, "unsupported", harness);
  }

  const at = nowIso();
  const project: MockProject = {
    project_id: body.project_id,
    name: body.name,
    path: body.path,
    default_harness: body.default_harness ?? journal.harnesses[0] ?? "claude",
    references: [],
    created_at: at,
    last_active_at: at,
    removedAt: null,
    isGitRepo: body.isGitRepo,
    remoteUrl: body.remoteUrl,
    branch: "main",
  };

  workspace.projects.set(project.project_id, project);
  addMockDir(workspace, relativeToHome(workspace, project.path) ?? "", project.isGitRepo);
  emitWorkspace(journal, null, { type: "project.created", data: projectOf(project) });

  return ok(201, reply(journal, project, false));
}

export function createMockProject(
  journal: MockJournal,
  body: { project_id: string; name: string; default_harness: Harness | null },
): ApiResult<ProjectReply> {
  const problem = folderNameProblem(body.name);
  const path = `${journal.workspace.projectsRoot}/${body.name}`;

  if (problem !== null) {
    return rejection(journal, "invalid", problem);
  }

  if (!journal.workspace.projects.has(body.project_id) && isMockDir(journal.workspace, path)) {
    return rejection(journal, "path_exists", `${path} already exists`);
  }

  return insertMockProject(journal, { ...body, path, isGitRepo: true, remoteUrl: null });
}

export function openMockProject(
  journal: MockJournal,
  body: { project_id: string; path: string; name: string | null; default_harness: Harness | null },
): ApiResult<ProjectReply> {
  const { workspace } = journal;
  const relative = relativeToHome(workspace, body.path);
  const name = body.name ?? baseName(body.path);
  const problem = displayNameProblem(name);

  if (problem !== null) {
    return rejection(journal, "invalid", problem);
  }

  if (relative === null) {
    return rejection(journal, "path_outside_home", "that folder is outside home");
  }

  if (!workspace.dirs.has(relative)) {
    return rejection(journal, "path_not_found", `no folder at ${body.path}`);
  }

  const taken = [...workspace.projects.values()].some(
    (project) =>
      project.removedAt === null &&
      project.path === body.path &&
      project.project_id !== body.project_id,
  );

  if (taken) {
    return rejection(journal, "project_exists", "a project already uses that folder");
  }

  const parent = workspace.dirs.get(relative.split("/").slice(0, -1).join("/")) ?? [];
  const isGitRepo = parent.some((entry) => entry.name === baseName(relative) && entry.is_git_repo);

  return insertMockProject(journal, { ...body, name, isGitRepo, remoteUrl: null });
}
