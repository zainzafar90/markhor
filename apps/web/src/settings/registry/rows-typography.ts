import { settingRow } from "./settings-row-spec.ts";

type FamilyKind = "ui" | "code" | "composer";
type SizeKind = "ui" | "prompt" | "code";

function familyRow(title: string, keywords: string, kind: FamilyKind) {
  return settingRow("appearance", title, keywords, async () => {
    const { saveFontFamily } = await import("../../typography/typography-store.ts");

    return saveFontFamily(kind, "");
  });
}

function sizeRow(title: string, keywords: string, kind: SizeKind) {
  return settingRow("appearance", title, keywords, async () => {
    const { saveFontSize } = await import("../../typography/typography-store.ts");

    return saveFontSize(kind, null);
  });
}

export const TYPOGRAPHY_ROWS = [
  familyRow("Interface font", "font family sans text app", "ui"),
  familyRow("Code font", "font family mono monospace diffs", "code"),
  familyRow("Prompt font", "font family composer message box", "composer"),
  sizeRow("Interface size", "font size scale text app", "ui"),
  sizeRow("Prompt size", "font size composer message box", "prompt"),
  sizeRow("Code size", "font size code blocks", "code"),
  settingRow("appearance", "Terminal size", "font size terminal pinch", async () => {
    const { resetTerminalSize } = await import("../../terminal/size/terminal-size-store.ts");

    return resetTerminalSize();
  }),
  settingRow("appearance", "Font smoothing", "antialiased auto macos", async () => {
    const { saveSmoothing } = await import("../../typography/typography-store.ts");

    return saveSmoothing("antialiased");
  }),
  settingRow("appearance", "Chat width", "comfortable wide full messages prompt", async () => {
    const { saveChatWidth } = await import("../../typography/typography-store.ts");

    return saveChatWidth("comfortable");
  }),
];
