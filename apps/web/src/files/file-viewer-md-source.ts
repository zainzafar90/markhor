import { createFlagStore } from "../markdown/rich-flag-store.ts";
import { deviceStorage } from "../settings/device-storage.ts";

/* on: markdown files open as source */
export const markdownSourceFlag = createFlagStore("markhor.file-markdown-source", deviceStorage);
