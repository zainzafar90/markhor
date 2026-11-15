import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { isSettled } from "../../conversations/sidebar-rows.ts";
import { currentKeptChats, keptKey } from "./shelve-keep-store.ts";
import { keepOpenPrsSetting, shelveAfterMs, shelveAfterSetting } from "./shelve-settings.ts";

export type ShelveRule = {
  afterMs: number;
  keepOpenPrs: boolean;
  /* chats the person said never to shelve */
  kept: ReadonlySet<string>;
};

/* these stay on the deck at any age */
export function holdsOnDeck(row: ChatRow, rule: ShelveRule): boolean {
  return row.pinned || rule.kept.has(keptKey(row)) || (rule.keepOpenPrs && row.openPr === true);
}

/* idle, read, quiet too long, not held */
export function shelvesWhenQuiet(row: ChatRow, now: number, rule: ShelveRule): boolean {
  return !holdsOnDeck(row, rule) && isSettled(row, now, rule.afterMs);
}

/* outside react: the saved settings now */
export function currentShelveRule(): ShelveRule {
  return {
    afterMs: shelveAfterMs(shelveAfterSetting.get()),
    keepOpenPrs: keepOpenPrsSetting.get() === "on",
    kept: currentKeptChats(),
  };
}
