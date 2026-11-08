export type MenuAction =
  | "copy-path"
  | "copy-relative"
  | "insert"
  | "editor"
  | "search"
  | "new-file"
  | "rename";

export const MENU_LABELS: Record<MenuAction, string> = {
  "copy-path": "Copy path",
  "copy-relative": "Copy relative path",
  insert: "Insert into message",
  editor: "Open in editor",
  search: "Search in this folder",
  "new-file": "New file",
  rename: "Rename",
};

/* folders take new files; files rename */
export function editActions(kind: "dir" | "file", canEdit: boolean): MenuAction[] {
  if (!canEdit) {
    return [];
  }

  return kind === "dir" ? ["new-file"] : ["rename"];
}

/* editor opens files, never folders; phones lack one */
export function menuActions(kind: "dir" | "file", device: { touch: boolean }): MenuAction[] {
  const actions: MenuAction[] = ["copy-path", "copy-relative", "insert"];

  if (kind === "file" && !device.touch) {
    actions.push("editor");
  }

  return actions;
}

export function menuPaths(
  root: string | null,
  path: string,
): { absolute: string; relative: string } {
  if (root === null) {
    return { absolute: path, relative: path };
  }

  return { absolute: `${root.replace(/\/$/, "")}/${path}`, relative: path };
}
