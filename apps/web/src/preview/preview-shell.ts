/* what the desktop app's page bridge offers for a preview window */
export type ShellPreview = { popOut(url: string): Promise<void> };

function isShellPreview(value: unknown): value is ShellPreview {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof Reflect.get(value, "popOut") === "function"
  );
}

/* null in browsers; only the app injects it */
export function shellPreview(): ShellPreview | null {
  const shell: unknown = Reflect.get(window, "__zenroShell");
  const preview: unknown =
    typeof shell === "object" && shell !== null ? Reflect.get(shell, "preview") : undefined;

  return isShellPreview(preview) ? preview : null;
}
