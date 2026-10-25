import { readAgentCommandsReply } from "./agent-commands-contract.ts";
import {
  readSaveStash,
  readStashList,
  readStashSaved,
  readStashTaken,
} from "./draft-stash-contract.ts";

/* stash and agent command lists */
export const COMPOSER_READERS: Record<string, (value: unknown) => unknown> = {
  "stash-save.json": readSaveStash,
  "reply-stash-list.json": readStashList,
  "reply-stash-saved.json": readStashSaved,
  "reply-stash-taken.json": readStashTaken,
  "reply-agent-commands.json": readAgentCommandsReply,
};
