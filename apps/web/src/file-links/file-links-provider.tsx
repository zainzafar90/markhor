import {
  lazy,
  Suspense,
  useCallback,
  useEffect,
  useMemo,
  useState,
  type ReactElement,
  type ReactNode,
} from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useFolderListing } from "../files/use-folder-files.ts";
import { deviceStorage } from "../markdown/code-run-setting.ts";
import { copyText } from "../ui/browser-copy.ts";
import { openFileInEditor } from "./editor-open.ts";
import { fileIndex, type FileRef } from "./file-link-scan.ts";
import { FileLinksContext, type FileLinks } from "./file-links-context.ts";
import "../styles/file-links.css";

const FileViewerDialog = lazy(() =>
  import("../files/file-viewer-dialog.tsx").then((module) => ({
    default: module.FileViewerDialog,
  })),
);

const NOTICE_MS = 4_000;

/* one chat's file links, shared by the transcript and the diff */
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
  const { files, root } = useFolderListing(conversationId, wanted);
  const index = useMemo(() => (files && root ? fileIndex(root, files) : null), [files, root]);

  /* another chat starts clean: no stale viewer or list request */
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
    (ref: FileRef): void => {
      void openFileInEditor({
        envKey,
        root,
        ref,
        storage: deviceStorage(),
        read: (path) => api.readFile(conversationId, path),
        navigate: (url) => window.location.assign(url),
        copy: copyText,
      }).then(setNotice);
    },
    [api, conversationId, envKey, root],
  );
  const readImage = useMemo(() => {
    const read = api.readImage;

    return read ? (path: string) => read.call(api, conversationId, path) : null;
  }, [api, conversationId]);
  const links = useMemo<FileLinks>(
    () => ({
      index,
      scope,
      want: () => setWanted(true),
      readImage,
      openViewer: setViewing,
      openEditor,
    }),
    [index, scope, readImage, openEditor],
  );

  return (
    <FileLinksContext value={links}>
      {props.children}
      {viewing && (
        <Suspense fallback={null}>
          <FileViewerDialog
            envKey={envKey}
            conversationId={conversationId}
            path={viewing.path}
            line={viewing.line}
            endLine={viewing.endLine}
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
