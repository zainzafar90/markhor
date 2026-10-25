import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

/* Zenro decides; no answer blocks the write */
export default function referenceGuard(pi: ExtensionAPI): void {
  pi.on("tool_call", async (event, ctx) => {
    if (event.toolName !== "write" && event.toolName !== "edit") {
      return undefined;
    }

    const path = typeof event.input.path === "string" ? event.input.path : "";
    const verdict = await ctx.ui.input("zenro.reference-write", path);

    if (verdict === "allow") {
      return undefined;
    }

    return { block: true, reason: verdict ?? "Denied in Zenro: the write was not confirmed" };
  });
}
