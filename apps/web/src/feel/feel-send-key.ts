import { createEnumSetting } from "./feel-enum-setting.ts";

export const SEND_KEYS = ["enter", "mod-enter"] as const;

export type SendKey = (typeof SEND_KEYS)[number];

export const sendKeySetting = createEnumSetting("markhor.send-key", SEND_KEYS, "enter");
