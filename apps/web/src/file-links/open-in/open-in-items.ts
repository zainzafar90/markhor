import type { MenuItem } from "../../ui/menu.tsx";
import { EDITORS, type EditorId } from "../editor-url.ts";

const NAMES: Record<EditorId, string> = { vscode: "VS Code", cursor: "Cursor", zed: "Zed" };

export function openInItems(input: { viewer(): void; editor(editor: EditorId): void }): MenuItem[] {
  return [
    { id: "viewer", label: "Open in viewer", run: input.viewer },
    ...EDITORS.map((editor) => ({
      id: editor,
      label: `Open in ${NAMES[editor]}`,
      run: () => input.editor(editor),
    })),
  ];
}
