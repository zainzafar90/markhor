import type { DiffFile } from "../contract/git/git-contract.ts";

export function publishLabel(hasRemote: boolean): string {
  return hasRemote ? "Commit, push & create PR" : "Publish to GitHub";
}

/* server builds same text when sent null */
export function commitTemplate(title: string, files: readonly Pick<DiffFile, "path">[]): string {
  return [title, "", ...files.map((file) => `- ${file.path}`)].join("\n");
}

export function messageToSend(edited: string, template: string): string | null {
  return edited.trim() === "" || edited === template ? null : edited;
}
