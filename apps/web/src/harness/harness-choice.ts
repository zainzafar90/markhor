import type { Harness } from "../contract/harness-contract.ts";

export const HARNESS_LABEL: Record<Harness, string> = {
  claude: "Claude Code",
  codex: "Codex",
  opencode: "OpenCode",
  pi: "Pi",
  fake: "Fake",
};

export type HarnessPicker =
  | { kind: "unknown" }
  | { kind: "single"; harness: Harness }
  | { kind: "choose"; options: readonly Harness[]; selected: Harness };

const STORAGE_KEY = "zenro.harness";

/* a remembered harness counts only while enabled */
export function pickerFor(
  enabled: readonly Harness[] | null,
  remembered: string | null,
): HarnessPicker {
  const fallback = enabled?.[0];

  if (!enabled || fallback === undefined) {
    return { kind: "unknown" };
  }

  if (enabled.length === 1) {
    return { kind: "single", harness: fallback };
  }

  const selected = enabled.find((harness) => harness === remembered) ?? fallback;

  return { kind: "choose", options: enabled, selected };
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
      return picker.selected;
    }
  }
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

export function rememberHarness(storage: StorageGetter<"setItem">, harness: Harness): void {
  try {
    storage().setItem(STORAGE_KEY, harness);
  } catch {
    return;
  }
}
