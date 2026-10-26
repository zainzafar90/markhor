import { readModelFavourites, readSetModelFavourite } from "./model-favourites-contract.ts";
import {
  readProjectScripts,
  readScriptRunList,
  readScriptRunReply,
  readSetProjectScripts,
  readStartScriptRun,
} from "./project-script-contract.ts";

/* scripts and favourites */
export const TOOL_READERS: Record<string, (value: unknown) => unknown> = {
  "model-favourite-set.json": readSetModelFavourite,
  "project-scripts-set.json": readSetProjectScripts,
  "reply-model-favourites.json": readModelFavourites,
  "reply-project-scripts.json": readProjectScripts,
  "reply-script-run.json": readScriptRunReply,
  "script-run-list.json": readScriptRunList,
  "script-run-start.json": readStartScriptRun,
};
