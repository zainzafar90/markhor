import { readExact, readUuid } from "../../contract-reader.ts";

export type CloneProgressFrame = {
  project_id: string;
  phase: string;
  percent: number | null;
};

export function readCloneProgressFrame(value: unknown): CloneProgressFrame {
  const frame = readExact(value, "project.clone_progress", ["project_id", "phase", "percent"]);

  return {
    project_id: readUuid(frame, "project_id"),
    phase: frame.str("phase"),
    percent: frame.nullableUint("percent"),
  };
}
