import { shellPart } from "../shell/shell-bridge.ts";

export type ShellPreview = { popOut(url: string): Promise<void> };

export function shellPreview(): ShellPreview | null {
  return shellPart<ShellPreview>("preview", ["popOut"]);
}
