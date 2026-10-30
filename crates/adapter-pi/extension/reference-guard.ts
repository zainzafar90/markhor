import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

/* Markhor decides; no answer blocks the write */
export default function referenceGuard(pi: ExtensionAPI): void {
  /* listed by get_commands: proves the guard loaded */
  pi.registerCommand("markhor-reference-guard", {
    description: "Markhor keeps reference folders read-only",
    handler: async () => {},
  });

  pi.on("tool_call", async (event, ctx) => {
    if (event.toolName !== "write" && event.toolName !== "edit") {
      return undefined;
    }

    const path = typeof event.input.path === "string" ? event.input.path : "";
    const verdict = await ctx.ui.input("markhor.reference-write", path);

    if (verdict === "allow") {
      return undefined;
    }

    return { block: true, reason: verdict ?? "Denied in Markhor: the write was not confirmed" };
  });
}
