import type { AccountView } from "../contract/account-contract.ts";
import type { LimitWindow } from "../contract/usage-limits-contract.ts";

export const WORK_ID = "01920000-0000-7000-8000-00000000a001";
export const PERSONAL_ID = "01920000-0000-7000-8000-00000000a002";
export const CODEX_ID = "01920000-0000-7000-8000-00000000a003";

const ROOT = "/Users/demo/.zenro/accounts";
const CHECKED = "2026-10-26T09:00:00.000Z";

export function loginCommand(variable: string, folder: string, command: string): string {
  return `${variable}='${folder}' ${command}`;
}

function claude(id: string, label: string, signedInAs: string): AccountView {
  const folder = `${ROOT}/claude/${id}`;

  return {
    account_id: id,
    harness: "claude",
    label,
    folder,
    created_at: CHECKED,
    sign_in: "signed_in",
    signed_in_as: signedInAs,
    checked_at: CHECKED,
    login_command: loginCommand("CLAUDE_CONFIG_DIR", folder, "claude auth login"),
    chats: 0,
  };
}

export function seedAccounts(): AccountView[] {
  const folder = `${ROOT}/codex/${CODEX_ID}`;

  return [
    claude(WORK_ID, "Work", "work@example.com"),
    claude(PERSONAL_ID, "Personal", "me@example.com"),
    {
      account_id: CODEX_ID,
      harness: "codex",
      label: "Codex home",
      folder,
      created_at: CHECKED,
      sign_in: "signed_out",
      signed_in_as: null,
      checked_at: CHECKED,
      login_command: loginCommand("CODEX_HOME", folder, "codex login --device-auth"),
      chats: 0,
    },
  ];
}

const HOUR = 3_600_000;

function window(used: number, hoursLeft: number): LimitWindow {
  const resetsAt = new Date(Date.now() + hoursLeft * HOUR).toISOString();

  return { id: "five_hour", label: "5-hour", used_fraction: used, resets_at: resetsAt };
}

/* Work is near its cap, Personal is not */
export function seedAccountWindows(id: string): LimitWindow[] {
  if (id === WORK_ID) {
    return [window(0.92, 1.4)];
  }

  return id === PERSONAL_ID ? [window(0.12, 3.1)] : [];
}
