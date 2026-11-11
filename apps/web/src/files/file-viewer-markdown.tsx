import { use, useMemo, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { FileText, RootId } from "../contract/workspace/folder-files-contract.ts";
import type { FileRef } from "../file-links/file-link-scan.ts";
import { FileLinksContext, type FileLinks } from "../file-links/file-links-context.ts";
import { MarkdownText } from "../markdown/blocks/markdown-text.tsx";
import { fileDir } from "./file-items.ts";
import { TruncationNote } from "./file-viewer-body.tsx";
import { folderIndex } from "./file-viewer-kind.ts";
import { useFolderListing } from "./use-folder-files.ts";

/* relative images resolve against this file's folder */
export function useFolderLinks(
  conversationId: string,
  path: string,
  rootId: RootId,
): FileLinks | null {
  const outer = use(FileLinksContext);
  const { api } = useAppSession();
  const listing = useFolderListing(conversationId, true, rootId);
  const folder = fileDir(path);
  const { files, root } = listing;

  return useMemo(() => {
    if (outer === null || files === null || root === null) {
      return null;
    }

    /* editor knows only chat root; others read-only */
    const inRoot = (ref: FileRef): FileRef => ({ ...ref, rootId });

    return {
      ...outer,
      index: folderIndex(root, files, folder),
      scope: `${outer.scope}:${rootId ?? ""}`,
      readImage: (image) => api.readImage(conversationId, image, rootId),
      readMedia: (media) => api.readMedia(conversationId, media, rootId),
      linkMedia: (media) => api.linkMedia(conversationId, media, rootId),
      openViewer: (ref) => outer.openViewer(inRoot(ref)),
      openEditor: (ref, editor) =>
        rootId === null ? outer.openEditor(ref, editor) : outer.openViewer(inRoot(ref)),
    };
  }, [outer, files, root, folder, api, conversationId, rootId]);
}

export function FileMarkdownView(props: { conversationId: string; file: FileText }): ReactElement {
  const { file } = props;
  const links = useFolderLinks(props.conversationId, file.path, file.root_id);
  const body = (
    <MarkdownText
      slot={`file:${props.conversationId}:${file.root_id ?? ""}:${file.path}`}
      text={file.text}
      streaming={false}
    />
  );

  return (
    <div className="file-markdown">
      <TruncationNote file={file} />
      <FileLinksContext value={links}>{body}</FileLinksContext>
    </div>
  );
}
