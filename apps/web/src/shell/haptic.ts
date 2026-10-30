import { shellGlobal } from "./shell-global.ts";

export type HapticKind = "send" | "stop" | "approve";

/* no-op in browsers and on the Mac; the phone app injects haptic */
export function haptic(kind: HapticKind): void {
  const shell: unknown = shellGlobal();
  const tick: unknown =
    typeof shell === "object" && shell !== null ? Reflect.get(shell, "haptic") : undefined;

  if (typeof tick !== "function") {
    return;
  }

  void Promise.resolve(tick(kind)).catch((error: unknown) => {
    console.warn("haptic: the app could not tick", error);
  });
}
