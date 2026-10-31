import { fail, readExact, readTag, readUuid } from "../contract-reader.ts";

/* hidden until output after after_seq, or until */
export type Snooze = { after_seq: number; until: string | null };

/* per chat, shared by every paired device */
export type ConversationMarks = { seen_seq: number; pinned: boolean; snooze: Snooze | null };

export type MarkChange =
  | { mark: "seen"; seq: number }
  | { mark: "pin"; pinned: boolean }
  | { mark: "snooze"; until: string | null }
  | { mark: "wake" };

export type MarksReply = {
  environment_id: string;
  replayed: boolean;
  conversation_id: string;
  marks: ConversationMarks;
};

function readSnooze(value: unknown, path: string): Snooze | null {
  if (value === null) {
    return null;
  }

  const snooze = readExact(value, path, ["after_seq", "until"]);

  return { after_seq: snooze.uint("after_seq"), until: snooze.nullableStr("until") };
}

export function readConversationMarks(value: unknown, path: string): ConversationMarks {
  const marks = readExact(value, path, ["seen_seq", "pinned", "snooze"]);

  return {
    seen_seq: marks.uint("seen_seq"),
    pinned: marks.bool("pinned"),
    snooze: readSnooze(marks.raw("snooze"), `${path}.snooze`),
  };
}

export function readMarkChange(value: unknown): MarkChange {
  const mark = readTag(value, "mark_change", "mark");

  switch (mark) {
    case "seen": {
      return { mark, seq: readExact(value, "mark_change", ["mark", "seq"]).uint("seq") };
    }
    case "pin": {
      return { mark, pinned: readExact(value, "mark_change", ["mark", "pinned"]).bool("pinned") };
    }
    case "snooze": {
      return {
        mark,
        until: readExact(value, "mark_change", ["mark", "until"]).nullableStr("until"),
      };
    }
    case "wake": {
      readExact(value, "mark_change", ["mark"]);
      return { mark };
    }
    default: {
      return fail("mark_change.mark", `unknown mark "${mark}"`);
    }
  }
}

export function readMarksReply(value: unknown): MarksReply {
  const reply = readExact(value, "marks_reply", [
    "environment_id",
    "replayed",
    "conversation_id",
    "marks",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    conversation_id: readUuid(reply, "conversation_id"),
    marks: readConversationMarks(reply.raw("marks"), "marks_reply.marks"),
  };
}
