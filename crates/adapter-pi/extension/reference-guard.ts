import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

/* Zenro decides; no answer blocks the write */
export default function referenceGuard(pi: ExtensionAPI): void {
  /* listed by get_commands: proves the guard loaded */
  pi.registerCommand("zenro-reference-guard", {
    description: "Zenro keeps reference folders read-only",
    handler: async () => {},
  });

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
