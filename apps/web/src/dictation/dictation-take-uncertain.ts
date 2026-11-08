import { MIC_MAY_BE_ON, type Notice } from "./dictation-notice.ts";
import type { TakeHandle } from "./dictation-recognizer.ts";

type Shown = { get(): { notice: Notice | null }; show(notice: Notice | null): void };

/* an unconfirmed close stays visible until the real end */
export function cancelHandle(handle: TakeHandle | null, shown: Shown): void {
  handle?.cancel().then(
    (closed) => {
      if (closed) {
        return;
      }

      shown.show(MIC_MAY_BE_ON);
      handle.closed?.then(() => {
        if (shown.get().notice === MIC_MAY_BE_ON) {
          shown.show(null);
        }
      });
    },
    (error: unknown) => {
      console.error("markhor: dictation cancel failed", error);
      shown.show(MIC_MAY_BE_ON);
    },
  );
}
