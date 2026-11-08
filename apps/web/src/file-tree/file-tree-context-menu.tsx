import type { ReactElement, RefObject } from "react";

import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { isTouchOnly } from "../file-links/touch-device.ts";
import { insertPathMention, openInEditor } from "../files/file-actions.ts";
import { copyText } from "../ui/browser-copy.ts";
import { seedScopedSearch } from "../project-search/project-search-scope.ts";
import { Menu, type MenuItem } from "../ui/menu.tsx";
import { useAppSession } from "../app/app-context.tsx";
import type { TreeNode } from "./file-tree-build.ts";
import { MENU_LABELS, menuActions, menuPaths, type MenuAction } from "./file-tree-menu.ts";

export type MenuTarget = { node: TreeNode; anchor: RefObject<HTMLElement | null> };

export function FileTreeContextMenu(props: {
  target: MenuTarget;
  envKey: string;
  conversationId: string;
  rootId: RootId;
  /* null until the list loads */
  root: string | null;
  onSearchProject: (() => void) | null;
  onNote(note: string | null): void;
  onClose(): void;
}): ReactElement {
  const session = useAppSession();
  const { node } = props.target;
  const paths = menuPaths(props.root, node.path);

  async function copy(text: string): Promise<void> {
    const result = await copyText(text);

    props.onNote(result.kind === "copied" ? "Copied." : "Could not copy.");
  }

  async function editor(): Promise<void> {
    props.onNote(
      await openInEditor({
        session,
        envKey: props.envKey,
        conversationId: props.conversationId,
        rootId: props.rootId,
        root: props.root,
        ref: { path: node.path, line: null, endLine: null, column: null },
      }),
    );
  }

  const run: Record<MenuAction, () => void> = {
    "copy-path": () => void copy(paths.absolute),
    "copy-relative": () => void copy(paths.relative),
    insert: () => {
      insertPathMention(
        props.conversationId,
        props.rootId === null ? paths.relative : paths.absolute,
        null,
      );
      props.onNote("Inserted into the message.");
    },
    editor: () => void editor(),
    search: () => {
      if (
        props.onSearchProject &&
        seedScopedSearch(props.envKey, props.conversationId, node.path)
      ) {
        props.onSearchProject();
      } else {
        props.onNote("Cannot search a folder name with spaces.");
      }
    },
  };
  /* project search covers the chat folder only */
  const searchable = node.kind === "dir" && props.rootId === null && props.onSearchProject !== null;
  const actions: MenuAction[] = menuActions(node.kind, { touch: isTouchOnly() });
  const items: MenuItem[] = (searchable ? [...actions, "search" as const] : actions).map(
    (action) => ({
      id: action,
      label: MENU_LABELS[action],
      run: run[action],
    }),
  );

  return (
    <Menu
      label={`Actions for ${node.name}`}
      items={items}
      anchor={props.target.anchor}
      align="start"
      onClose={props.onClose}
    />
  );
}
