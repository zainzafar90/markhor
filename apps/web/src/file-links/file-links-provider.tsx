import {
  Suspense,
  useCallback,
  useEffect,
  useMemo,
  useState,
  type ReactElement,
  type ReactNode,
} from "react";

import { useAppSession } from "../app/app-context.tsx";
import { viewerProps } from "../files/file-viewer-lines.ts";
import { useFilePrefetch } from "../files/use-file-prefetch.ts";
import { useFolderListing } from "../files/use-folder-files.ts";
import { FileViewerDialog } from "../shell/pane-chunks.ts";
import { FileViewerSkeleton } from "../shell/pane-skeletons.tsx";
import { deviceStorage } from "../settings/device-storage.ts";
import { copyText } from "../ui/browser-copy.ts";
import { openFileInEditor } from "./editor-open.ts";
import type { EditorId } from "./editor-url.ts";
import { fileIndex, type FileRef } from "./file-link-scan.ts";
import { FileLinksContext, type FileLinks } from "./file-links-context.ts";
import "../styles/file-links.css";

const NOTICE_MS = 4_000;

export function FileLinksProvider(props: {
  envKey: string;
  conversationId: string;
  children: ReactNode;
}): ReactElement {
  const { envKey, conversationId } = props;
  const { api } = useAppSession();
  const [wanted, setWanted] = useState(false);
  const [viewing, setViewing] = useState<FileRef | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const scope = `${envKey}:${conversationId}`;
  const [scoped, setScoped] = useState(scope);
  const prefetchFile = useFilePrefetch(conversationId);
  const { files, root } = useFolderListing(conversationId, wanted);
  const index = useMemo(() => (files && root ? fileIndex(root, files) : null), [files, root]);

  /* new chat starts clean: no stale requests */
  if (scoped !== scope) {
    setScoped(scope);
    setWanted(false);
    setViewing(null);
    setNotice(null);
  }

  useEffect(() => {
    if (notice === null) {
      return;
    }

    const timer = window.setTimeout(() => setNotice(null), NOTICE_MS);

    return () => window.clearTimeout(timer);
  }, [notice]);

  const openEditor = useCallback(
    (ref: FileRef, editor?: EditorId): void => {
      void openFileInEditor({
        envKey,
        root,
        ref,
        editor,
        storage: deviceStorage(),
        read: (path) => api.readFile(conversationId, path),
        navigate: (url) => window.location.assign(url),
        copy: copyText,
      }).then(setNotice);
    },
    [api, conversationId, envKey, root],
  );
  const readImage = useMemo(
    () => (path: string) => api.readImage(conversationId, path),
    [api, conversationId],
  );
  const readMedia = useMemo(
    () => (path: string) => api.readMedia(conversationId, path),
    [api, conversationId],
  );
  const linkMedia = useMemo(
    () => (path: string) => api.linkMedia(conversationId, path),
    [api, conversationId],
  );
  const links = useMemo<FileLinks>(
    () => ({
      index,
      scope,
      want: () => setWanted(true),
      readImage,
      readMedia,
      linkMedia,
      prefetch: (ref) => prefetchFile(ref.path, ref.rootId ?? null),
      openViewer: setViewing,
      openEditor,
    }),
    [index, scope, readImage, readMedia, linkMedia, openEditor, prefetchFile],
  );

  return (
    <FileLinksContext value={links}>
      {props.children}
      {viewing && (
        <Suspense
          fallback={<FileViewerSkeleton path={viewing.path} onClose={() => setViewing(null)} />}
        >
          <FileViewerDialog
            envKey={envKey}
            conversationId={conversationId}
            {...viewerProps(viewing)}
            onClose={() => setViewing(null)}
          />
        </Suspense>
      )}
      {notice && (
        <p className="file-link-notice" role="status">
          {notice}
        </p>
      )}
    </FileLinksContext>
  );
}
