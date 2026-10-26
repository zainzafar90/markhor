import { use, useMemo, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { FileText, RootId } from "../contract/folder-files-contract.ts";
import { FileLinksContext, type FileLinks } from "../file-links/file-links-context.ts";
import { MarkdownText } from "../markdown/markdown-text.tsx";
import { fileDir } from "./file-items.ts";
import { folderIndex, joinInFolder } from "./file-viewer-kind.ts";
import { useFolderListing } from "./use-folder-files.ts";

/* relative images resolve against this file's folder */
function useFolderLinks(conversationId: string, path: string, rootId: RootId): FileLinks | null {
  const outer = use(FileLinksContext);
  const { api } = useAppSession();
  const listing = useFolderListing(conversationId, true, rootId);
  const folder = fileDir(path);
  const { files, root } = listing;

  return useMemo(() => {
    if (outer === null || files === null || root === null) {
      return null;
    }

    return {
      ...outer,
      index: folderIndex(root, files, folder),
      scope: `${outer.scope}:${rootId ?? ""}:${folder}`,
      readImage: (image) => api.readImage(conversationId, joinInFolder(folder, image), rootId),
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
      <FileLinksContext value={links}>{body}</FileLinksContext>
    </div>
  );
}
