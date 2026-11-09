import { SIGN_IN_STATES, type SignInState } from "./agent-cli-contract.ts";
import { readExact, readUuid, type Reader } from "../contract-reader.ts";
import { HARNESSES, readHarness, type Harness } from "./harness-contract.ts";

export const MAX_ACCOUNT_LABEL_CHARS = 40;

/* only these agents take a config folder */
export const ACCOUNT_HARNESSES = ["claude", "codex", "pi"] as const;

export type AccountHarness = (typeof ACCOUNT_HARNESSES)[number];

/* never a credential; folder is path only */
export type AccountView = {
  account_id: string;
  harness: Harness;
  label: string;
  folder: string;
  created_at: string;
  sign_in: SignInState;
  signed_in_as: string | null;
  checked_at: string | null;
  login_command: string;
  chats: number;
};

export type FoundFolder = { harness: Harness; folder: string };

export type AccountList = {
  environment_id: string;
  accounts: AccountView[];
  found: FoundFolder[];
};

export type AddAccountRequest = { harness: Harness; label: string; folder?: string };

export type RenameAccountRequest = { label: string };

export type AccountReply = { environment_id: string; account: AccountView };

export type RemovedAccount = { environment_id: string; account_id: string; folder: string };

const VIEW_KEYS = [
  "account_id",
  "harness",
  "label",
  "folder",
  "created_at",
  "sign_in",
  "signed_in_as",
  "checked_at",
  "login_command",
  "chats",
] as const;

function readAccountView(value: unknown, path: string): AccountView {
  const view = readExact(value, path, VIEW_KEYS);

  return {
    account_id: readUuid(view, "account_id"),
    harness: readHarness(view.raw("harness"), `${path}.harness`),
    label: view.str("label"),
    folder: view.str("folder"),
    created_at: view.str("created_at"),
    sign_in: view.oneOf("sign_in", SIGN_IN_STATES),
    signed_in_as: view.nullableStr("signed_in_as"),
    checked_at: view.nullableStr("checked_at"),
    login_command: view.str("login_command"),
    chats: view.uint("chats"),
  };
}

function readFound(value: unknown, path: string): FoundFolder {
  const found = readExact(value, path, ["harness", "folder"]);

  return { harness: found.oneOf("harness", HARNESSES), folder: found.str("folder") };
}

export function readAccountList(value: unknown): AccountList {
  const list = readExact(value, "accounts", ["environment_id", "accounts", "found"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    accounts: list
      .list("accounts")
      .map((item, index) => readAccountView(item, `accounts.accounts[${index}]`)),
    found: list.list("found").map((item, index) => readFound(item, `accounts.found[${index}]`)),
  };
}

export function readAccountReply(value: unknown): AccountReply {
  const reply = readExact(value, "account", ["environment_id", "account"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    account: readAccountView(reply.raw("account"), "account.account"),
  };
}

export function readRemovedAccount(value: unknown): RemovedAccount {
  const removed = readExact(value, "account_removed", ["environment_id", "account_id", "folder"]);

  return {
    environment_id: readUuid(removed, "environment_id"),
    account_id: readUuid(removed, "account_id"),
    folder: removed.str("folder"),
  };
}

function optionalFolder(request: Reader): { folder?: string } {
  return request.raw("folder") === undefined ? {} : { folder: request.str("folder") };
}

export function readAddAccountRequest(value: unknown): AddAccountRequest {
  const request = readExact(value, "add_account", ["harness", "label"], ["folder"]);

  return {
    harness: request.oneOf("harness", HARNESSES),
    label: request.str("label"),
    ...optionalFolder(request),
  };
}

export function readRenameAccountRequest(value: unknown): RenameAccountRequest {
  const request = readExact(value, "rename_account", ["label"]);

  return { label: request.str("label") };
}

/* absent: the Default account */
export function readOptionalAccountId(reader: Reader, key: string): { account?: string } {
  return reader.raw(key) === undefined ? {} : { account: readUuid(reader, key) };
}

/* conversation_id is null; clients refetch accounts */
export type AccountEventBody = { type: "accounts.changed"; data: Record<string, never> };

export function readAccountEvent(
  type: AccountEventBody["type"],
  value: unknown,
  path: string,
): AccountEventBody {
  readExact(value, path, []);

  return { type, data: {} };
}
