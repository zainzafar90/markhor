import {
  MAX_ACCOUNT_LABEL_CHARS,
  type AccountHarness,
  type AddAccountRequest,
} from "../contract/account-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";

export type AddForm = { harness: AccountHarness; label: string; folder: string };

export function labelProblem(label: string): string | null {
  const trimmed = label.trim();

  if (trimmed === "") {
    return "Give the account a name.";
  }

  return trimmed.length > MAX_ACCOUNT_LABEL_CHARS
    ? `Use ${MAX_ACCOUNT_LABEL_CHARS} characters or fewer.`
    : null;
}

export function folderProblem(folder: string): string | null {
  const trimmed = folder.trim();

  return trimmed === "" || trimmed.startsWith("/") ? null : "Use a full path that starts with /.";
}

export function addRequest(form: AddForm): AddAccountRequest {
  const folder = form.folder.trim();

  return {
    harness: form.harness,
    label: form.label.trim(),
    ...(folder === "" ? {} : { folder }),
  };
}

const NOTHING_COPIED = "Nothing is copied: sign in once, then it stays signed in.";

export function freshFolderNotice(harness: Harness): string | null {
  if (harness === "claude") {
    return `A new Claude folder has none of your ~/.claude settings, memory, agents, commands and MCP servers. ${NOTHING_COPIED}`;
  }

  return `A new folder starts empty, with none of your existing config. ${NOTHING_COPIED}`;
}
