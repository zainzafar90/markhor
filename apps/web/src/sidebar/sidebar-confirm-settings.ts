import { createEnumSetting } from "../feel/feel-enum-setting.ts";

export const CONFIRM_CHOICES = ["ask", "skip"] as const;

export type ConfirmChoice = (typeof CONFIRM_CHOICES)[number];

export const archiveConfirmSetting = createEnumSetting(
  "markhor.sidebar.archive-confirm",
  CONFIRM_CHOICES,
  "ask",
);

export const unpinConfirmSetting = createEnumSetting(
  "markhor.sidebar.unpin-confirm",
  CONFIRM_CHOICES,
  "skip",
);
