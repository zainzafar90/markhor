import { readOptionalFlag } from "../workspace/attachment-contract.ts";
import { fail, readExact, readNullableUuid, readTag, readUuid } from "../contract-reader.ts";
import { readAgentSwitched, type AgentSwitched } from "./handoff-contract.ts";

type SessionCut = {
  /* first dropped turn; null: nothing is dropped */
  drops_run: string | null;
  /* null: keep all, or find it at fork */
  keep_until: string | null;
  new_session_id: string;
  /* exactly that one turn goes */
  single?: boolean;
};

type StoredCut =
  | { kind: "fresh"; new_session_id: string }
  | { kind: "fork"; source_session_id: string; cut: SessionCut };

export type Rewound = {
  rewind_id: string;
  drops_run: string;
  /* blocks from here on fold, queued messages excepted */
  from_ordinal: number;
  turns: number;
  restore_id: string | null;
  files_restored: number;
  cut: StoredCut | null;
  agent?: AgentSwitched;
};

export type Forked = {
  source_conversation_id: string;
  source_title: string;
  source_run_id: string;
  up_to_ordinal: number;
  copied: number;
  truncated: boolean;
  cut: StoredCut | null;
};

export type RewindEventBody =
  | { type: "conversation.rewound"; data: Rewound }
  | { type: "conversation.rewind_undone"; data: { rewind_id: string } }
  | { type: "conversation.rewind_interrupted"; data: { restore_id: string } }
  | { type: "conversation.forked"; data: Forked }
  | { type: "run.native_turn"; data: { turn_ref: string } };

const REWIND_EVENT_TYPES = [
  "conversation.rewound",
  "conversation.rewind_undone",
  "conversation.rewind_interrupted",
  "conversation.forked",
  "run.native_turn",
] as const satisfies readonly RewindEventBody["type"][];

export function rewindEventType(type: string): RewindEventBody["type"] | undefined {
  return REWIND_EVENT_TYPES.find((candidate) => candidate === type);
}

function readSessionCut(value: unknown, path: string): SessionCut {
  const cut = readExact(value, path, ["drops_run", "keep_until", "new_session_id"], ["single"]);

  return {
    drops_run: readNullableUuid(cut, "drops_run"),
    keep_until: cut.nullableStr("keep_until"),
    new_session_id: cut.str("new_session_id"),
    ...(readOptionalFlag(cut, "single") && { single: true }),
  };
}

function readStoredCut(value: unknown, path: string): StoredCut | null {
  if (value === null) {
    return null;
  }

  const tag = readTag(value, path, "kind");

  if (tag === "fresh") {
    const fresh = readExact(value, path, ["kind", "new_session_id"]);

    return { kind: "fresh", new_session_id: fresh.str("new_session_id") };
  }

  if (tag !== "fork") {
    return fail(`${path}.kind`, `unknown cut kind "${tag}"`);
  }

  const fork = readExact(value, path, ["kind", "source_session_id", "cut"]);

  return {
    kind: "fork",
    source_session_id: fork.str("source_session_id"),
    cut: readSessionCut(fork.raw("cut"), `${path}.cut`),
  };
}

export function readRewound(value: unknown, path: string): Rewound {
  const data = readExact(
    value,
    path,
    ["rewind_id", "drops_run", "from_ordinal", "turns", "restore_id", "files_restored", "cut"],
    ["agent"],
  );

  return {
    rewind_id: readUuid(data, "rewind_id"),
    drops_run: readUuid(data, "drops_run"),
    from_ordinal: data.uint("from_ordinal"),
    turns: data.uint("turns"),
    restore_id: readNullableUuid(data, "restore_id"),
    files_restored: data.uint("files_restored"),
    cut: readStoredCut(data.raw("cut"), `${path}.cut`),
    ...(data.raw("agent") !== undefined && {
      agent: readAgentSwitched(data.raw("agent"), `${path}.agent`),
    }),
  };
}

function readForked(value: unknown, path: string): Forked {
  const data = readExact(value, path, [
    "source_conversation_id",
    "source_title",
    "source_run_id",
    "up_to_ordinal",
    "copied",
    "truncated",
    "cut",
  ]);

  return {
    source_conversation_id: readUuid(data, "source_conversation_id"),
    source_title: data.str("source_title"),
    source_run_id: readUuid(data, "source_run_id"),
    up_to_ordinal: data.uint("up_to_ordinal"),
    copied: data.uint("copied"),
    truncated: data.bool("truncated"),
    cut: readStoredCut(data.raw("cut"), `${path}.cut`),
  };
}

export function readRewindEvent(
  type: RewindEventBody["type"],
  value: unknown,
  path: string,
): RewindEventBody {
  switch (type) {
    case "conversation.rewound": {
      return { type, data: readRewound(value, path) };
    }
    case "conversation.rewind_undone": {
      return {
        type,
        data: { rewind_id: readUuid(readExact(value, path, ["rewind_id"]), "rewind_id") },
      };
    }
    case "conversation.rewind_interrupted": {
      return {
        type,
        data: { restore_id: readUuid(readExact(value, path, ["restore_id"]), "restore_id") },
      };
    }
    case "conversation.forked": {
      return { type, data: readForked(value, path) };
    }
    case "run.native_turn": {
      return { type, data: { turn_ref: readExact(value, path, ["turn_ref"]).str("turn_ref") } };
    }
  }
}
