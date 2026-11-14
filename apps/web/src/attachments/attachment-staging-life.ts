import type { OutboxClock } from "../send/send-clock.ts";
import type { StorageLike } from "../send/send-record.ts";
import type { AttachmentApi } from "./attachment-api.ts";
import type { prepareAttachment } from "./attachment-prepare.ts";

type PreviewUrls = Pick<typeof URL, "createObjectURL" | "revokeObjectURL">;

export type StagingOptions = {
  api: AttachmentApi;
  clock: Pick<OutboxClock, "setTimeout" | "clearTimeout">;
  storage: StorageLike;
  /* the environment key: drafts are per server */
  scope: string;
  now(): number;
  urls?: PreviewUrls;
  prepare?: typeof prepareAttachment;
};

type StagingLife = {
  /* hands out timers only while alive */
  clock: Pick<OutboxClock, "setTimeout">;
  alive(): boolean;
  end(): void;
  /* a dev remount reuses the session */
  revive(): void;
};

/* a disposed session schedules nothing, ever */
export function stagingLife(clock: Pick<OutboxClock, "setTimeout" | "clearTimeout">): StagingLife {
  const timers = new Set<unknown>();
  let ended = false;

  return {
    clock: {
      setTimeout(run, ms) {
        if (ended) {
          return null;
        }

        const handle = clock.setTimeout(() => {
          timers.delete(handle);
          run();
        }, ms);

        timers.add(handle);
        return handle;
      },
    },
    alive: () => !ended,
    revive() {
      ended = false;
    },
    end() {
      ended = true;
      timers.forEach((handle) => clock.clearTimeout(handle));
      timers.clear();
    },
  };
}
