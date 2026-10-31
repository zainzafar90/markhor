import { readExact } from "../contract-reader.ts";

export const ANTIGRAVITY_ID = "antigravity";

export const ANTIGRAVITY_STATUSES = [
  "unsupported",
  "not_installed",
  "installing",
  "signed_out",
  "signing_in",
  "ready",
  "unknown",
] as const;

export type AntigravityStatus = (typeof ANTIGRAVITY_STATUSES)[number];

export const ANTIGRAVITY_PROBLEMS = [
  "download_failed",
  "checksum_mismatch",
  "archive_invalid",
  "disk_failed",
  "sign_in_failed",
  "sign_in_timed_out",
] as const;

export type AntigravityProblem = (typeof ANTIGRAVITY_PROBLEMS)[number];

export type AntigravityView = {
  status: AntigravityStatus;
  version: string | null;
  /* the server lists it as an ACP agent; else a restart is due */
  loaded: boolean;
  problem: AntigravityProblem | null;
};

export function readAntigravity(value: unknown): AntigravityView {
  const view = readExact(value, "antigravity", ["status", "version", "loaded", "problem"]);

  return {
    status: view.oneOf("status", ANTIGRAVITY_STATUSES),
    version: view.nullableStr("version"),
    loaded: view.bool("loaded"),
    problem: view.nullableOneOf("problem", ANTIGRAVITY_PROBLEMS),
  };
}
