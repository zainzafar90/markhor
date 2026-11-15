import { readConversationList } from "../conversation/conversation-contract.ts";
import { readMarkChange, readMarksReply } from "../conversation/conversation-marks-contract.ts";
import { readShelfReply, readShelfSetting } from "./shelf-contract.ts";

export const SHELF_READERS: Record<string, (value: unknown) => unknown> = {
  "settings-shelf.json": readShelfSetting,
  "reply-shelf.json": readShelfReply,
  "reply-shelf-unset.json": readShelfReply,
  "conversation-mark-keep-on-deck.json": readMarkChange,
  "reply-marks-keep-on-deck.json": readMarksReply,
  "conversation-list-keep-on-deck.json": readConversationList,
};

/* older servers omit the mark */
export const SHELF_OPTIONAL: Record<string, readonly string[]> = {
  "reply-marks-keep-on-deck.json": ["keep_on_deck"],
  "conversation-list-keep-on-deck.json": ["keep_on_deck"],
};
