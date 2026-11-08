import { useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { failureMessage } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { chatKey } from "../environments/env-query-keys.ts";
import { askToLeave } from "../file-editor/file-editor-leave.ts";
import { fileEditsQuery } from "../file-editor/file-editor-queries.ts";
import { listingKey } from "../files/folder-listing-key.ts";
import { baseName, folderOf, joinPath } from "./file-name-rules.ts";
import { FileNameDialog } from "./file-name-dialog.tsx";

export type Naming = { kind: "create"; folder: string } | { kind: "rename"; path: string };

export type FileNaming = {
  /* chat folder only, edits on */
  canEdit: boolean;
  dialog: ReactElement | null;
  /* renaming the open file asks to leave */
  request(naming: Naming): void;
};

type Actions = {
  create(folder: string, name: string): Promise<string | null>;
  rename(from: string, name: string): Promise<string | null>;
};

function refresh(client: QueryClient, envKey: string, conversationId: string): Promise<unknown> {
  return Promise.all([
    client.invalidateQueries({ queryKey: listingKey(envKey, conversationId, null) }),
    client.invalidateQueries({ queryKey: chatKey("file")(envKey, conversationId) }),
    client.invalidateQueries({ queryKey: chatKey("file-image")(envKey, conversationId) }),
  ]);
}

function namingDialog(naming: Naming, actions: Actions, close: () => void): ReactElement {
  if (naming.kind === "create") {
    return (
      <FileNameDialog
        title="New file"
        label={naming.folder === "" ? "File name" : `File name in ${naming.folder}`}
        initial=""
        submitLabel="Create"
        busyLabel="Creating…"
        submit={(name) => actions.create(naming.folder, name)}
        onClose={close}
      />
    );
  }

  return (
    <FileNameDialog
      title="Rename file"
      label="File name"
      initial={baseName(naming.path)}
      submitLabel="Rename"
      busyLabel="Renaming…"
      submit={(name) => actions.rename(naming.path, name)}
      onClose={close}
    />
  );
}

export function useFileNaming(props: {
  conversationId: string;
  rootId: RootId;
  openPath: string | null;
  /* created file, or renamed open file */
  onOpen(path: string): void;
}): FileNaming {
  const session = useAppSession();
  const client = useQueryClient();
  const edits = useQuery(fileEditsQuery(session));
  const [naming, setNaming] = useState<Naming | null>(null);
  const { conversationId } = props;
  const envKey = session.environment.key;
  const actions: Actions = {
    async create(folder, name) {
      const path = joinPath(folder, name);
      const result = await session.api.createFile(conversationId, { path });

      if (result.kind !== "ok") {
        return failureMessage(result, session.reportUnauthorized);
      }

      await refresh(client, envKey, conversationId);
      props.onOpen(path);

      return null;
    },
    async rename(from, name) {
      const to = joinPath(folderOf(from), name);
      const result = await session.api.renameFile(conversationId, { from, to });

      if (result.kind !== "ok") {
        return failureMessage(result, session.reportUnauthorized);
      }

      await refresh(client, envKey, conversationId);

      if (from === props.openPath) {
        props.onOpen(to);
      }

      return null;
    },
  };

  function request(next: Naming): void {
    if (next.kind === "rename" && next.path === props.openPath) {
      void askToLeave().then((leave) => leave && setNaming(next));
    } else {
      setNaming(next);
    }
  }

  return {
    canEdit: props.rootId === null && edits.data?.enabled === true,
    dialog: naming === null ? null : namingDialog(naming, actions, () => setNaming(null)),
    request,
  };
}
