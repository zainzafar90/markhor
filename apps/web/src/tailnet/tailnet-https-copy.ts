import type { TailnetHttps } from "./tailnet-contract.ts";

/* the row's one-line note */
export function tailnetNote(state: TailnetHttps | undefined, failed: boolean): string {
  if (failed) {
    return "Could not read Tailscale from this server.";
  }

  if (state === undefined) {
    return "Checking Tailscale…";
  }

  switch (state.phase) {
    case "on":
      return `On. Reachable at ${state.address ?? "your tailnet address"}.`;
    case "off":
      return "Off. Adds an https address on your tailnet; the http address keeps working.";
    default:
      return state.message ?? "Tailscale HTTPS is not available.";
  }
}
