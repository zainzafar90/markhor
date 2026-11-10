import { createEnumSetting } from "../feel/feel-enum-setting.ts";

export const CHAT_SORTS = ["activity", "created", "name"] as const;
export const CHAT_GROUPINGS = ["project", "status", "flat"] as const;

export type ChatSort = (typeof CHAT_SORTS)[number];
export type ChatGrouping = (typeof CHAT_GROUPINGS)[number];

export const chatSortSetting = createEnumSetting("markhor.sidebar.sort", CHAT_SORTS, "activity");
export const chatGroupingSetting = createEnumSetting(
  "markhor.sidebar.grouping",
  CHAT_GROUPINGS,
  "project",
);
