import { createContext } from "react";

import type { FileIndex, FileRef } from "./file-link-scan.ts";

/* null outside an open chat: paths stay plain text */
export type FileLinks = {
  /* null until the chat's file list has loaded */
  index: FileIndex | null;
  /* asks for the file list once something could link */
  want(): void;
  openViewer(ref: FileRef): void;
  openEditor(ref: FileRef): void;
};

export const FileLinksContext = createContext<FileLinks | null>(null);
