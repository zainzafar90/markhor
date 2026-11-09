import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import { HARNESSES, type Harness } from "../contract/agent/harness-contract.ts";

export const HARNESS_LABEL: Record<Harness, string> = {
  claude: "Claude Code",
  codex: "Codex",
  opencode: "OpenCode",
  pi: "Pi",
  cursor: "Cursor",
  acp: "ACP agent",
  fake: "Fake",
};

/* key: harness name, or acp:<id> */
export type HarnessPicker =
  | { kind: "unknown" }
  | { kind: "single"; harness: Harness; acpAgent?: string }
  | { kind: "choose"; options: readonly string[]; selected: string };

const STORAGE_KEY = "markhor.harness";
const ACP_PREFIX = "acp:";

export function acpKey(id: string): string {
  return `${ACP_PREFIX}${id}`;
}

export function agentKeys(enabled: readonly Harness[], acpAgents: readonly AcpAgent[]): string[] {
  return enabled.flatMap((harness) =>
    harness === "acp" ? acpAgents.map((agent) => acpKey(agent.id)) : [harness],
  );
}

export function keyOfAgent(harness: Harness | null, acpAgent: string | null): string {
  if (harness === null) {
    return "";
  }

  return acpAgent === null ? harness : acpKey(acpAgent);
}

export function harnessOfKey(key: string): Harness | null {
  if (key.startsWith(ACP_PREFIX)) {
    return "acp";
  }

  return HARNESSES.find((harness) => harness === key) ?? null;
}

export function acpAgentOfKey(key: string): string | null {
  return key.startsWith(ACP_PREFIX) ? key.slice(ACP_PREFIX.length) : null;
}

function singleFor(key: string): HarnessPicker {
  const harness = harnessOfKey(key);
  const acpAgent = acpAgentOfKey(key);

  if (harness === null) {
    return { kind: "unknown" };
  }

  return acpAgent === null ? { kind: "single", harness } : { kind: "single", harness, acpAgent };
}

/* a remembered choice counts only while enabled */
export function pickerFor(
  enabled: readonly Harness[] | null,
  remembered: string | null,
  acpAgents: readonly AcpAgent[] = [],
): HarnessPicker {
  const keys = enabled === null ? [] : agentKeys(enabled, acpAgents);
  const fallback = keys[0];

  if (fallback === undefined) {
    return { kind: "unknown" };
  }

  if (keys.length === 1) {
    return singleFor(fallback);
  }

  const selected = keys.find((key) => key === remembered) ?? fallback;

  return { kind: "choose", options: keys, selected };
}

export function chosenHarness(picker: HarnessPicker): Harness | null {
  switch (picker.kind) {
    case "unknown": {
      return null;
    }
    case "single": {
      return picker.harness;
    }
    case "choose": {
      return harnessOfKey(picker.selected);
    }
  }
}

/* null for every native agent */
export function chosenAcpAgent(picker: HarnessPicker): string | null {
  switch (picker.kind) {
    case "unknown": {
      return null;
    }
    case "single": {
      return picker.acpAgent ?? null;
    }
    case "choose": {
      return acpAgentOfKey(picker.selected);
    }
  }
}

function acpPlacement(picker: HarnessPicker): { acpAgent?: string } {
  const acpAgent = chosenAcpAgent(picker);

  return acpAgent === null ? {} : { acpAgent };
}

export function harnessFields(picker: HarnessPicker): {
  harness: Harness | null;
  acpAgent?: string;
} {
  return { harness: chosenHarness(picker), ...acpPlacement(picker) };
}

export function optionLabel(key: string, acpAgents: readonly AcpAgent[]): string {
  const id = acpAgentOfKey(key);

  if (id !== null) {
    return acpAgents.find((agent) => agent.id === id)?.label ?? id;
  }

  const harness = harnessOfKey(key);

  return harness === null ? key : HARNESS_LABEL[harness];
}

/* a getter, since reaching localStorage itself can throw */
type StorageGetter<K extends keyof Storage> = () => Pick<Storage, K>;

/* a convenience; storage failures are ignored */
export function readRememberedHarness(storage: StorageGetter<"getItem">): string | null {
  try {
    return storage().getItem(STORAGE_KEY);
  } catch {
    return null;
  }
}

/* false when storage refused the write */
export function rememberHarness(storage: StorageGetter<"setItem">, key: string): boolean {
  try {
    storage().setItem(STORAGE_KEY, key);

    return true;
  } catch {
    return false;
  }
}

/* choice holds this session even if storage refuses */
export function sessionHarnessChoice(storage: StorageGetter<"getItem" | "setItem">): {
  read(): string | null;
  choose(key: string): boolean;
} {
  let chosen: string | null = null;

  return {
    read: () => chosen ?? readRememberedHarness(storage),
    choose(key) {
      chosen = key;

      return rememberHarness(storage, key);
    },
  };
}
