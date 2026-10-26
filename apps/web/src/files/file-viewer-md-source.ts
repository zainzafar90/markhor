import { createFlagStore } from "../markdown/rich-flag-store.ts";
import { deviceStorage } from "../markdown/code-run-setting.ts";

/* on: markdown files open as source */
export const markdownSourceFlag = createFlagStore("zenro.file-markdown-source", deviceStorage);
