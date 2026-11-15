import { fail, readExact, readTag, readUuid } from "../contract-reader.ts";

/* hidden until output after after_seq, or until */
export type Snooze = { after_seq: number; until: string | null };

/* shared by every device; auto_resume absent: off */
export type ConversationMarks = {
  seen_seq: number;
  pinned: boolean;
  snooze: Snooze | null;
  auto_resume?: boolean;
  /* never shelved, on every device; absent: off */
  keep_on_deck?: boolean;
  /* custom place in its project; absent: default order */
  order?: number;
};

export type MarkChange =
  | { mark: "seen"; seq: number }
  | { mark: "pin"; pinned: boolean }
  | { mark: "snooze"; until: string | null }
  | { mark: "wake" }
  | { mark: "auto_resume"; auto_resume: boolean }
  | { mark: "keep_on_deck"; keep_on_deck: boolean }
  | { mark: "move"; target: string; place: "before" | "after" };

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

  const read = {
    seen_seq: marks.uint("seen_seq"),
    pinned: marks.bool("pinned"),
    snooze: readSnooze(marks.raw("snooze"), `${path}.snooze`),
  };
  const autoResume = marks.nullableBool("auto_resume");
  const keep = marks.nullableBool("keep_on_deck");
  const order = marks.nullableUint("order");
  const withResume = autoResume === null ? read : { ...read, auto_resume: autoResume };
  const withKeep = keep === null ? withResume : { ...withResume, keep_on_deck: keep };

  return order === null ? withKeep : { ...withKeep, order };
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
    case "auto_resume": {
      const fields = readExact(value, "mark_change", ["mark", "auto_resume"]);

      return { mark, auto_resume: fields.bool("auto_resume") };
    }
    case "keep_on_deck": {
      const fields = readExact(value, "mark_change", ["mark", "keep_on_deck"]);

      return { mark, keep_on_deck: fields.bool("keep_on_deck") };
    }
    case "move": {
      const fields = readExact(value, "mark_change", ["mark", "target", "place"]);

      return {
        mark,
        target: readUuid(fields, "target"),
        place: fields.oneOf("place", ["before", "after"]),
      };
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
