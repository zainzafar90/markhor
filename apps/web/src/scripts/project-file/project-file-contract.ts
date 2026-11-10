import { fail, readExact, readUuid } from "../../contract/contract-reader.ts";
import {
  readScript,
  type ProjectScript,
} from "../../contract/workspace/project-script-contract.ts";

/* repo root markhor.json; read only, nothing in it runs */
export const PROJECT_FILE_NAME = "markhor.json";

export type ProjectFile = {
  environment_id: string;
  project_id: string;
  found: boolean;
  scripts: ProjectScript[];
  ignored: string[];
  problem: string | null;
};

export function readProjectFile(value: unknown): ProjectFile {
  const reply = readExact(value, "project_file", [
    "environment_id",
    "project_id",
    "found",
    "scripts",
    "ignored",
    "problem",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    project_id: readUuid(reply, "project_id"),
    found: reply.bool("found"),
    scripts: reply
      .list("scripts")
      .map((item, at) => readScript(item, `project_file.scripts[${at}]`)),
    ignored: reply.list("ignored").map((item, at) => {
      if (typeof item !== "string") {
        return fail(`project_file.ignored[${at}]`, "expected string");
      }

      return item;
    }),
    problem: reply.nullableStr("problem"),
  };
}
