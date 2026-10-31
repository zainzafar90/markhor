import { readExact, readUuid, readUuidItem } from "../contract-reader.ts";

export const WARM_CAPS = ["two", "five", "unlimited"] as const;

export type WarmCap = (typeof WARM_CAPS)[number];

/* one per server */
export type WarmChatsSettings = { enabled: boolean; cap: WarmCap };

/* warm: chats whose agent is parked now */
export type WarmChatsReply = WarmChatsSettings & {
  environment_id: string;
  idle_minutes: number;
  warm: string[];
};

export function readWarmChatsReply(value: unknown): WarmChatsReply {
  const reply = readExact(value, "warm_chats", [
    "environment_id",
    "enabled",
    "cap",
    "idle_minutes",
    "warm",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    enabled: reply.bool("enabled"),
    cap: reply.oneOf("cap", WARM_CAPS),
    idle_minutes: reply.uint("idle_minutes"),
    warm: reply.list("warm").map((id, index) => readUuidItem(id, `warm_chats.warm[${index}]`)),
  };
}
