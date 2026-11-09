import { shellPart } from "../shell/shell-bridge.ts";

type ShellEditor = { open(url: string, root: string): Promise<void> };

/* desktop app checks the path; browsers navigate */
export function openEditorUrl(url: string, root: string, navigate: (url: string) => void): void {
  const editor = shellPart<ShellEditor>("editor", ["open"]);

  if (editor === null) {
    navigate(url);

    return;
  }

  editor.open(url, root).catch((error: unknown) => console.warn("cannot open the editor", error));
}
