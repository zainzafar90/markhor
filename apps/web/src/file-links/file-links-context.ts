import { createContext } from "react";

import type { ApiResult } from "../api/api-result.ts";
import type { LoadedImage } from "../files/file-image-loaded.ts";
import type { PrefetchHandlers } from "../files/file-prefetch-handlers.ts";
import type { MediaLinkRead, MediaRead } from "../media/media-api.ts";
import type { EditorId } from "./editor-url.ts";
import type { FileIndex, FileRef } from "./file-link-scan.ts";

/* null outside an open chat: plain text */
export type FileLinks = {
  /* null until the chat's file list has loaded */
  index: FileIndex | null;
  /* loads the file list once something could link */
  want(): void;
  /* env and chat: keys anything cached per chat */
  scope: string;
  /* null when this server has no image read */
  readImage: ((path: string) => Promise<ApiResult<LoadedImage>>) | null;
  /* absent: this server cannot stream media */
  readMedia?: MediaRead;
  /* absent: whole download only */
  linkMedia?: MediaLinkRead;
  prefetch(ref: FileRef): PrefetchHandlers;
  openViewer(ref: FileRef): void;
  /* editor: this open only */
  openEditor(ref: FileRef, editor?: EditorId): void;
};

export const FileLinksContext = createContext<FileLinks | null>(null);
