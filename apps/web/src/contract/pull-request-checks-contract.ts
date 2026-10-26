import { readExact } from "./contract-reader.ts";
import { CHECKS_SUMMARIES, type ChecksSummary } from "./git-status-contract.ts";
import { readCut, type PrCut } from "./pull-request-facts-contract.ts";

export const PR_CHECK_STATES = ["failing", "pending", "passing", "skipped", "cancelled"] as const;

export type PrCheckState = (typeof PR_CHECK_STATES)[number];

export type PrCheck = {
  name: string;
  state: PrCheckState;
  required: boolean | null;
  duration_ms: number | null;
  details_url: string | null;
  /* a GitHub Actions run that Re-run failed checks can start again */
  rerunnable: boolean;
};

/* read for one head only; failing first, then pending, then the rest */
export type PrChecks = {
  head_sha: string;
  summary: ChecksSummary;
  checks: PrCheck[];
  cut: PrCut;
};

function readCheck(value: unknown, path: string): PrCheck {
  const check = readExact(value, path, [
    "name",
    "state",
    "required",
    "duration_ms",
    "details_url",
    "rerunnable",
  ]);

  return {
    name: check.str("name"),
    state: check.oneOf("state", PR_CHECK_STATES),
    required: check.nullableBool("required"),
    duration_ms: check.nullableUint("duration_ms"),
    details_url: check.nullableStr("details_url"),
    rerunnable: check.bool("rerunnable"),
  };
}

export function readChecks(value: unknown, path: string): PrChecks {
  const checks = readExact(value, path, ["head_sha", "summary", "checks", "cut"]);

  return {
    head_sha: checks.str("head_sha"),
    summary: checks.oneOf("summary", CHECKS_SUMMARIES),
    checks: checks.list("checks").map((item, index) => readCheck(item, `${path}.checks[${index}]`)),
    cut: readCut(checks.raw("cut"), `${path}.cut`),
  };
}
