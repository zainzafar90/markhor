import { fail, readExact, readTag, type Reader } from "../contract-reader.ts";

export const PR_LIST_PAGE = 50;

/* never a silent cut */
export type PrCut = { shown: number; total: number };

export const REVIEW_DECISIONS = [
  "approved",
  "changes_requested",
  "review_required",
  "not_required",
] as const;

export type ReviewDecision = (typeof REVIEW_DECISIONS)[number];

export const MERGEABLE_STATES = ["clean", "conflicting", "unknown"] as const;

export type Mergeable = (typeof MERGEABLE_STATES)[number];

export const PR_REASONS = [
  "checks_failing",
  "changes_requested",
  "review_requested",
  "conflicts_with_base",
  "ready_to_merge",
] as const;

export type PrReason = (typeof PR_REASONS)[number];

export const PR_GROUPS = ["needs_you", "yours", "others"] as const;

export type PrGroup = (typeof PR_GROUPS)[number];

const PR_FAILURE_CLASSES = [
  "gh_missing",
  "gh_logged_out",
  "gh_rate_limited",
  "pr_not_found",
  "gh_unreachable",
  "gh_timeout",
] as const;

export type PrFailureClass = (typeof PR_FAILURE_CLASSES)[number];

/* null when the host gave no time */
export type PrFailure = { class: PrFailureClass; reset_at: string | null };

/* a failed section leaves the others */
export type PrSection<T> = { state: "ready"; data: T } | { state: "failed"; data: PrFailure };

const PR_PARTS = ["header", "checks", "conversation", "files"] as const;

export type PrPart = (typeof PR_PARTS)[number];

export type PrUpdated = { repo: string; number: number; head: string | null; parts: PrPart[] };

export function readCut(value: unknown, path: string): PrCut {
  const cut = readExact(value, path, ["shown", "total"]);
  const shown = cut.uint("shown");
  const total = cut.uint("total");

  if (shown > total) {
    return fail(path, "shown is more than total");
  }

  return { shown, total };
}

export function readParts(reader: Reader, key: string): PrPart[] {
  return reader.list(key).map((item, index) => {
    const found = PR_PARTS.find((part) => part === item);

    return found ?? fail(`${reader.path}.${key}[${index}]`, "expected a PR part");
  });
}

function readFailure(value: unknown, path: string): PrFailure {
  const failure = readExact(value, path, ["class", "reset_at"]);

  return {
    class: failure.oneOf("class", PR_FAILURE_CLASSES),
    reset_at: failure.nullableStr("reset_at"),
  };
}

export function readSection<T>(
  value: unknown,
  path: string,
  readData: (data: unknown, path: string) => T,
): PrSection<T> {
  const section = readExact(value, path, ["state", "data"]);
  const state = readTag(value, path, "state");
  const data = section.raw("data");

  if (state === "ready") {
    return { state, data: readData(data, `${path}.data`) };
  }

  if (state === "failed") {
    return { state, data: readFailure(data, `${path}.data`) };
  }

  return fail(`${path}.state`, `unknown section state "${state}"`);
}

export function readPrUpdated(value: unknown, path: string): PrUpdated {
  const updated = readExact(value, path, ["repo", "number", "head", "parts"]);

  return {
    repo: updated.str("repo"),
    number: updated.uint("number"),
    head: updated.nullableStr("head"),
    parts: readParts(updated, "parts"),
  };
}

export function readNames(reader: Reader, key: string): string[] {
  return reader.list(key).map((item, index) => {
    if (typeof item !== "string") {
      return fail(`${reader.path}.${key}[${index}]`, "expected string");
    }

    return item;
  });
}
