import { fail, readExact, readTag, readUuid, type Reader } from "../contract-reader.ts";
import {
  CONVERSATION_MODES,
  type ConversationMode,
} from "../conversation/conversation-contract.ts";
import { readOptionalAcpAgentId } from "../agent/acp-agent-contract.ts";
import { readHarness, type Harness } from "../agent/harness-contract.ts";

export const MIN_EVERY_MINUTES = 15;
export const MAX_EVERY_MINUTES = 10_080;

export type Schedule =
  | { kind: "once"; at: string }
  | { kind: "at_time"; time: string; weekdays: number[] }
  | { kind: "every"; minutes: number };

/* no permission field: runs never raise one */
export type ScheduleTarget =
  | { kind: "chat"; conversation_id: string }
  | {
      kind: "new_chat";
      project_id: string;
      mode: ConversationMode;
      harness: Harness | null;
      /* acp only: which configured agent */
      acp_agent?: string;
      model: string | null;
      effort: string | null;
    };

function readWeekdays(reader: Reader): number[] {
  return reader.list("weekdays").map((item, index) => {
    const path = `${reader.path}.weekdays[${index}]`;

    if (typeof item !== "number" || !Number.isInteger(item) || item < 0 || item > 6) {
      return fail(path, "expected a weekday from 0 to 6");
    }

    return item;
  });
}

export function readSchedule(value: unknown, path: string): Schedule {
  const kind = readTag(value, path, "kind");

  switch (kind) {
    case "once": {
      return { kind, at: readExact(value, path, ["kind", "at"]).str("at") };
    }
    case "at_time": {
      const reader = readExact(value, path, ["kind", "time", "weekdays"]);

      return { kind, time: reader.str("time"), weekdays: readWeekdays(reader) };
    }
    case "every": {
      return { kind, minutes: readExact(value, path, ["kind", "minutes"]).uint("minutes") };
    }
    default: {
      return fail(`${path}.kind`, `unknown schedule kind "${kind}"`);
    }
  }
}

function readTargetHarness(reader: Reader): Harness | null {
  const raw = reader.raw("harness");

  return raw === null ? null : readHarness(raw, `${reader.path}.harness`);
}

export function readScheduleTarget(value: unknown, path: string): ScheduleTarget {
  const kind = readTag(value, path, "kind");

  switch (kind) {
    case "chat": {
      const reader = readExact(value, path, ["kind", "conversation_id"]);

      return { kind, conversation_id: readUuid(reader, "conversation_id") };
    }
    case "new_chat": {
      const reader = readExact(
        value,
        path,
        ["kind", "project_id", "mode", "harness", "model", "effort"],
        ["acp_agent"],
      );

      return {
        kind,
        project_id: readUuid(reader, "project_id"),
        mode: reader.oneOf("mode", CONVERSATION_MODES),
        harness: readTargetHarness(reader),
        ...readOptionalAcpAgentId(reader, "acp_agent"),
        model: reader.nullableStr("model"),
        effort: reader.nullableStr("effort"),
      };
    }
    default: {
      return fail(`${path}.kind`, `unknown schedule target "${kind}"`);
    }
  }
}
