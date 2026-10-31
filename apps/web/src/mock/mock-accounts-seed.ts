import type { AccountView } from "../contract/agent/account-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { LimitWindow } from "../contract/agent/usage-limits-contract.ts";

export const WORK_ID = "01920000-0000-7000-8000-00000000a001";
export const PERSONAL_ID = "01920000-0000-7000-8000-00000000a002";
export const CODEX_ID = "01920000-0000-7000-8000-00000000a003";

const ROOT = "/Users/demo/.markhor/accounts";
const CHECKED = "2026-10-26T09:00:00.000Z";

const VARIABLE: Partial<Record<Harness, [string, string]>> = {
  claude: ["CLAUDE_CONFIG_DIR", "claude auth login"],
  codex: ["CODEX_HOME", "codex login --device-auth"],
  pi: ["PI_CODING_AGENT_DIR", "pi"],
};

/* signed in exactly when it names who */
export function accountView(fields: {
  id: string;
  harness: Harness;
  label: string;
  folder?: string;
  createdAt: string;
  signedInAs: string | null;
  checkedAt: string | null;
}): AccountView {
  const { id, harness, signedInAs } = fields;
  const folder = fields.folder ?? `${ROOT}/${harness}/${id}`;
  const [variable, command] = VARIABLE[harness] ?? ["", ""];

  return {
    account_id: id,
    harness,
    label: fields.label,
    folder,
    created_at: fields.createdAt,
    sign_in: signedInAs === null ? "signed_out" : "signed_in",
    signed_in_as: signedInAs,
    checked_at: fields.checkedAt,
    login_command: `${variable}='${folder}' ${command}`,
    chats: 0,
  };
}

function seeded(
  id: string,
  harness: Harness,
  label: string,
  signedInAs: string | null,
): AccountView {
  return accountView({ id, harness, label, createdAt: CHECKED, signedInAs, checkedAt: CHECKED });
}

export function seedAccounts(): AccountView[] {
  return [
    seeded(WORK_ID, "claude", "Work", "work@example.com"),
    seeded(PERSONAL_ID, "claude", "Personal", "me@example.com"),
    seeded(CODEX_ID, "codex", "Codex home", null),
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
