import { readExact, readUuid } from "../contract-reader.ts";

export const SHELVE_AFTER = ["1", "3", "7", "14", "never"] as const;

export type ShelveAfter = (typeof SHELVE_AFTER)[number];

export type ShelfSetting = { after: ShelveAfter; keep_open_prs: boolean };

/* false: values are defaults */
export type ShelfReply = ShelfSetting & { environment_id: string; configured: boolean };

export function readShelfSetting(value: unknown): ShelfSetting {
  const setting = readExact(value, "shelf_setting", ["after", "keep_open_prs"]);

  return {
    after: setting.oneOf("after", SHELVE_AFTER),
    keep_open_prs: setting.bool("keep_open_prs"),
  };
}

export function readShelfReply(value: unknown): ShelfReply {
  const reply = readExact(value, "shelf_reply", [
    "environment_id",
    "configured",
    "after",
    "keep_open_prs",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    configured: reply.bool("configured"),
    after: reply.oneOf("after", SHELVE_AFTER),
    keep_open_prs: reply.bool("keep_open_prs"),
  };
}
