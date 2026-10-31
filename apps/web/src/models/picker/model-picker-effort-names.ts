import { DEFAULT_EFFORT } from "../../contract/agent/agent-controls-contract.ts";

const NAMES: Record<string, string> = { xhigh: "Extra High" };

function capital(text: string): string {
  return `${text.slice(0, 1).toUpperCase()}${text.slice(1)}`;
}

export function effortName(effort: string): string {
  if (effort === DEFAULT_EFFORT) {
    return "Default";
  }

  return NAMES[effort] ?? capital(effort);
}
