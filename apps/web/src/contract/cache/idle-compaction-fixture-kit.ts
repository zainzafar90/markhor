import { readIdleCompactionReply, readIdleCompactionSetting } from "./idle-compaction-contract.ts";

export const IDLE_COMPACTION_READERS: Record<string, (value: unknown) => unknown> = {
  "reply-idle-compaction.json": readIdleCompactionReply,
  "settings-idle-compaction.json": readIdleCompactionSetting,
};
