import { fail, readExact, readTag, readUuid } from "../contract-reader.ts";

export const BASE_KINDS = ["local", "remote"] as const;

export type BaseKind = (typeof BASE_KINDS)[number];

export type BaseCandidate = {
  name: string;
  kind: BaseKind;
  commit: string;
  current: boolean;
  is_default: boolean;
};

/* current is null on a detached head */
export type BaseList = {
  environment_id: string;
  current: string | null;
  default_branch: string | null;
  detached: boolean;
  bases: BaseCandidate[];
};

/* what happened to the base's upstream before branching */
export type BaseFetch =
  | { outcome: "fetched" }
  | { outcome: "no_upstream" }
  | { outcome: "fell_back"; reason: string };

function readBase(value: unknown, path: string): BaseCandidate {
  const base = readExact(value, path, ["name", "kind", "commit", "current", "is_default"]);

  return {
    name: base.str("name"),
    kind: base.oneOf("kind", BASE_KINDS),
    commit: base.str("commit"),
    current: base.bool("current"),
    is_default: base.bool("is_default"),
  };
}

export function readBaseList(value: unknown): BaseList {
  const list = readExact(value, "bases", [
    "environment_id",
    "current",
    "default_branch",
    "detached",
    "bases",
  ]);

  return {
    environment_id: readUuid(list, "environment_id"),
    current: list.nullableStr("current"),
    default_branch: list.nullableStr("default_branch"),
    detached: list.bool("detached"),
    bases: list.list("bases").map((item, index) => readBase(item, `bases.bases[${index}]`)),
  };
}

export function readBaseFetch(value: unknown, path: string): BaseFetch {
  const outcome = readTag(value, path, "outcome");

  if (outcome === "fetched" || outcome === "no_upstream") {
    readExact(value, path, ["outcome"]);

    return { outcome };
  }

  if (outcome !== "fell_back") {
    return fail(`${path}.outcome`, "expected fetched, no_upstream or fell_back");
  }

  const fetch = readExact(value, path, ["outcome", "reason"]);

  return { outcome, reason: fetch.str("reason") };
}
