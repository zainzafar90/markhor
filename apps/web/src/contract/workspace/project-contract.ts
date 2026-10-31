import { readExact, readOptionalStr, readUuid, type Reader } from "../contract-reader.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";

/* read-only for agents; path is absolute */
export type ReferenceDir = { path: string; hint: string | null };

export type ProjectFacts = {
  project_id: string;
  name: string;
  path: string;
  default_harness: Harness;
  references: ReferenceDir[];
};

export type Project = ProjectFacts & { created_at: string; last_active_at: string };

export type CreateProject = { project_id: string; name: string; default_harness: Harness | null };

export type OpenProject = {
  project_id: string;
  path: string;
  name: string | null;
  default_harness: Harness | null;
};

export type CloneProject = {
  project_id: string;
  url: string;
  name: string | null;
  default_harness: Harness | null;
};

/* null leaves a field unchanged */
export type UpdateProject = {
  name: string | null;
  default_harness: Harness | null;
  references: ReferenceDir[] | null;
};

export type ProjectReply = { environment_id: string; replayed: boolean; project: Project };

export type ProjectList = {
  environment_id: string;
  projects: Project[];
  next_cursor: string | null;
};

const FACT_KEYS = ["project_id", "name", "path", "default_harness", "references"];

function readReferenceDir(value: unknown, path: string): ReferenceDir {
  const reference = readExact(value, path, ["path", "hint"]);

  return { path: reference.str("path"), hint: reference.nullableStr("hint") };
}

function readReferences(reader: Reader, key: string): ReferenceDir[] {
  return reader
    .list(key)
    .map((item, index) => readReferenceDir(item, `${reader.path}.${key}[${index}]`));
}

function factsOf(reader: Reader): ProjectFacts {
  return {
    project_id: readUuid(reader, "project_id"),
    name: reader.str("name"),
    path: reader.str("path"),
    default_harness: reader.oneOf("default_harness", HARNESSES),
    references: readReferences(reader, "references"),
  };
}

export function readProjectFacts(value: unknown, path: string): ProjectFacts {
  return factsOf(readExact(value, path, FACT_KEYS));
}

function readProject(value: unknown, path: string): Project {
  const project = readExact(value, path, [...FACT_KEYS, "created_at", "last_active_at"]);

  return {
    ...factsOf(project),
    created_at: project.str("created_at"),
    last_active_at: project.str("last_active_at"),
  };
}

export function readCreateProject(value: unknown): CreateProject {
  const body = readExact(value, "create_project", ["project_id", "name"], ["default_harness"]);

  return {
    project_id: readUuid(body, "project_id"),
    name: body.str("name"),
    default_harness: body.nullableOneOf("default_harness", HARNESSES),
  };
}

export function readOpenProject(value: unknown): OpenProject {
  const body = readExact(
    value,
    "open_project",
    ["project_id", "path"],
    ["name", "default_harness"],
  );

  return {
    project_id: readUuid(body, "project_id"),
    path: body.str("path"),
    name: readOptionalStr(body, "name"),
    default_harness: body.nullableOneOf("default_harness", HARNESSES),
  };
}

export function readCloneProject(value: unknown): CloneProject {
  const body = readExact(
    value,
    "clone_project",
    ["project_id", "url"],
    ["name", "default_harness"],
  );

  return {
    project_id: readUuid(body, "project_id"),
    url: body.str("url"),
    name: readOptionalStr(body, "name"),
    default_harness: body.nullableOneOf("default_harness", HARNESSES),
  };
}

export function readUpdateProject(value: unknown): UpdateProject {
  const body = readExact(value, "update_project", [], ["name", "default_harness", "references"]);
  const references = body.raw("references");

  return {
    name: readOptionalStr(body, "name"),
    default_harness: body.nullableOneOf("default_harness", HARNESSES),
    references:
      references === undefined || references === null ? null : readReferences(body, "references"),
  };
}

export function readProjectReply(value: unknown): ProjectReply {
  const reply = readExact(value, "project_reply", ["environment_id", "replayed", "project"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    project: readProject(reply.raw("project"), "project_reply.project"),
  };
}

export function readProjectList(value: unknown): ProjectList {
  const list = readExact(value, "projects", ["environment_id", "projects", "next_cursor"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    projects: list
      .list("projects")
      .map((item, index) => readProject(item, `projects.projects[${index}]`)),
    next_cursor: list.nullableStr("next_cursor"),
  };
}
