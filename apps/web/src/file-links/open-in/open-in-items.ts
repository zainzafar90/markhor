import type { MenuItem } from "../../ui/menu.tsx";
import { EDITORS, type EditorId } from "../editor-url.ts";

export const EDITOR_NAMES: Record<EditorId, string> = {
  vscode: "VS Code",
  cursor: "Cursor",
  zed: "Zed",
};

export function openInItems(input: {
  viewer(): void;
  editor(editor: EditorId): void;
  /* defaults to every editor */
  offered?: readonly EditorId[];
}): MenuItem[] {
  return [
    { id: "viewer", label: "Open in viewer", run: input.viewer },
    ...(input.offered ?? EDITORS).map((editor) => ({
      id: editor,
      label: `Open in ${EDITOR_NAMES[editor]}`,
      run: () => input.editor(editor),
    })),
  ];
}
