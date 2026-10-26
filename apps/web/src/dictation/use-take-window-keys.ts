import { useEffect } from "react";

import type { Combo } from "../shortcuts/shortcut-combo.ts";
import { holdKeyAction } from "./dictation-hold-key.ts";
import type { TakeController } from "./dictation-take-types.ts";

/* catch releases before a take renders */
export function useTakeWindowKeys(controller: TakeController, combo: Combo | null): void {
  useEffect(() => {
    const onKeyUp = (event: KeyboardEvent): void => {
      if (combo && holdKeyAction("keyup", event, combo) === "release") {
        controller.release("key");
      }
    };
    const onKeyDown = (event: KeyboardEvent): void => {
      if (event.key === "Escape" && controller.get().view.phase !== "idle") {
        event.preventDefault();
        event.stopPropagation();
        controller.cancel();
      }
    };
    const stop = (): void => controller.stop();
    const onVisible = (): void => {
      if (document.visibilityState === "hidden") {
        controller.hide();
      }
    };

    window.addEventListener("keyup", onKeyUp);
    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("blur", stop);
    document.addEventListener("visibilitychange", onVisible);

    return () => {
      window.removeEventListener("keyup", onKeyUp);
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("blur", stop);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, [controller, combo]);
}
