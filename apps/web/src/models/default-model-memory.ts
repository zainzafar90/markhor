import type { Harness } from "../contract/agent/harness-contract.ts";

const PREFIX = "markhor.model.ran.";

/* agents only name Default's model during a run */
export function rememberedDefault(harness: Harness): string | null {
  try {
    return localStorage.getItem(`${PREFIX}${harness}`);
  } catch {
    return null;
  }
}

export function rememberDefault(harness: Harness, model: string): void {
  try {
    localStorage.setItem(`${PREFIX}${harness}`, model);
  } catch (error) {
    console.warn("models: cannot keep the default model's name", error);
  }
}
