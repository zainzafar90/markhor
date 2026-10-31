import { DEFAULT_EFFORT } from "../../contract/agent-controls-contract.ts";

const FULL: Record<string, string> = { xhigh: "Extra High" };
const SHORT: Record<string, string> = { xhigh: "XHigh" };

function capital(text: string): string {
  return `${text.slice(0, 1).toUpperCase()}${text.slice(1)}`;
}

/* short: a segment label that must fit six to a row */
export function effortName(effort: string, short = false): string {
  if (effort === DEFAULT_EFFORT) {
    return "Default";
  }

  return (short ? SHORT : FULL)[effort] ?? capital(effort);
}
