import { fail, readExact, readNullableUuid, readTag, readUuid } from "../contract-reader.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";

export const IMPORTED_ROLES = ["user", "assistant"] as const;
export type ImportedRole = (typeof IMPORTED_ROLES)[number];

type SessionReadiness = { state: "ready" } | { state: "unreadable"; reason: string };

export type SessionRow = {
  native_session_id: string;
  title: string;
  preview: string | null;
  modified_ms: number;
  size_bytes: number;
  /* written recently; advice, not a lock */
  maybe_open: boolean;
  readiness: SessionReadiness;
  /* already a Markhor chat */
  conversation_id: string | null;
  /* account folder it was found under */
  account: string | null;
};

export type SessionList = {
  environment_id: string;
  host: string;
  harness: Harness;
  sessions: SessionRow[];
  next_cursor: string | null;
  truncated: boolean;
};

export type ImportSession = {
  conversation_id: string;
  harness: Harness;
  native_session_id: string;
};

export type SessionImportedReply = {
  environment_id: string;
  conversation_id: string;
  already_imported: boolean;
  replayed: boolean;
};

export type ImportInfo = {
  harness: Harness;
  native_session_id: string;
  shown: number;
  skipped: number;
  imported_at: string;
  terminal_active: boolean;
};

export type ImportStatusReply = {
  environment_id: string;
  conversation_id: string;
  import: ImportInfo | null;
};

const ROW_KEYS = [
  "native_session_id",
  "title",
  "preview",
  "modified_ms",
  "size_bytes",
  "maybe_open",
  "readiness",
  "conversation_id",
];

function readReadiness(value: unknown, path: string): SessionReadiness {
  const state = readTag(value, path, "state");

  if (state === "ready") {
    readExact(value, path, ["state"]);
    return { state };
  }

  if (state === "unreadable") {
    return { state, reason: readExact(value, path, ["state", "reason"]).str("reason") };
  }

  return fail(`${path}.state`, `unknown readiness "${state}"`);
}

function readRow(value: unknown, path: string): SessionRow {
  const row = readExact(value, path, ROW_KEYS);

  return {
    native_session_id: row.str("native_session_id"),
    title: row.str("title"),
    preview: row.nullableStr("preview"),
    modified_ms: row.uint("modified_ms"),
    size_bytes: row.uint("size_bytes"),
    maybe_open: row.bool("maybe_open"),
    readiness: readReadiness(row.raw("readiness"), `${path}.readiness`),
    conversation_id: readNullableUuid(row, "conversation_id"),
    account: row.nullableStr("account"),
  };
}

export function readSessionList(value: unknown): SessionList {
  const keys = ["environment_id", "host", "harness", "sessions", "next_cursor", "truncated"];
  const list = readExact(value, "sessions", keys);

  return {
    environment_id: readUuid(list, "environment_id"),
    host: list.str("host"),
    harness: list.oneOf("harness", HARNESSES),
    sessions: list.list("sessions").map((row, index) => readRow(row, `sessions[${index}]`)),
    next_cursor: list.nullableStr("next_cursor"),
    truncated: list.bool("truncated"),
  };
}

export function readImportSession(value: unknown): ImportSession {
  const body = readExact(value, "import", ["conversation_id", "harness", "native_session_id"]);

  return {
    conversation_id: readUuid(body, "conversation_id"),
    harness: body.oneOf("harness", HARNESSES),
    native_session_id: body.str("native_session_id"),
  };
}

export function readSessionImportedReply(value: unknown): SessionImportedReply {
  const keys = ["environment_id", "conversation_id", "already_imported", "replayed"];
  const reply = readExact(value, "imported", keys);

  return {
    environment_id: readUuid(reply, "environment_id"),
    conversation_id: readUuid(reply, "conversation_id"),
    already_imported: reply.bool("already_imported"),
    replayed: reply.bool("replayed"),
  };
}

export function readImportInfo(value: unknown, path: string): ImportInfo {
  const keys = ["harness", "native_session_id", "shown", "skipped", "imported_at"];
  const info = readExact(value, path, [...keys, "terminal_active"]);

  return {
    harness: info.oneOf("harness", HARNESSES),
    native_session_id: info.str("native_session_id"),
    shown: info.uint("shown"),
    skipped: info.uint("skipped"),
    imported_at: info.str("imported_at"),
    terminal_active: info.bool("terminal_active"),
  };
}

export function readImportStatusReply(value: unknown): ImportStatusReply {
  const reply = readExact(value, "import", ["environment_id", "conversation_id", "import"]);
  const info = reply.raw("import");

  return {
    environment_id: readUuid(reply, "environment_id"),
    conversation_id: readUuid(reply, "conversation_id"),
    import: info === null ? null : readImportInfo(info, "import.import"),
  };
}

export type ImportCandidate = {
  path: string;
  title: string;
  harnesses: Harness[];
  sessions: number;
  last_active_ms: number;
  /* already a project here */
  project_id: string | null;
  /* labels of the accounts whose folders hold sessions */
  accounts: string[];
};

export type ImportCandidates = {
  environment_id: string;
  host: string;
  candidates: ImportCandidate[];
  /* older folders were left out */
  truncated: boolean;
};

function isHarness(value: unknown): value is Harness {
  return HARNESSES.some((harness) => harness === value);
}

function readLabels(items: unknown[], path: string): string[] {
  return items.map((item, index) => {
    return typeof item === "string" ? item : fail(`${path}.accounts[${index}]`, "expected string");
  });
}

function readCandidate(value: unknown, path: string): ImportCandidate {
  const keys = ["path", "title", "harnesses", "sessions", "last_active_ms", "project_id"];
  const row = readExact(value, path, keys);

  return {
    path: row.str("path"),
    title: row.str("title"),
    harnesses: row.list("harnesses").map((item, index) => {
      return isHarness(item) ? item : fail(`${path}.harnesses[${index}]`, "unknown harness");
    }),
    sessions: row.uint("sessions"),
    last_active_ms: row.uint("last_active_ms"),
    project_id: readNullableUuid(row, "project_id"),
    accounts: row.raw("accounts") === undefined ? [] : readLabels(row.list("accounts"), path),
  };
}

export function readImportCandidates(value: unknown): ImportCandidates {
  const keys = ["environment_id", "host", "candidates", "truncated"];
  const reply = readExact(value, "candidates", keys);

  return {
    environment_id: readUuid(reply, "environment_id"),
    host: reply.str("host"),
    candidates: reply
      .list("candidates")
      .map((row, index) => readCandidate(row, `candidates[${index}]`)),
    truncated: reply.bool("truncated"),
  };
}
