import type { SteerMode } from "../steer/steer-gate.ts";
import type { ComposerSteer } from "../steer/use-composer-steer.ts";

export type ComposerSubmit = {
  canSend: boolean;
  /* why Send waits, when it does */
  waiting: string | null;
  error: string | null;
  /* the default now; setting: the saved choice */
  mode: SteerMode;
  setting: SteerMode;
  steer: ComposerSteer;
  submit(other: boolean): void;
  steerNow(): void;
  sendAsNew(): void;
  stop(): void;
  /* Stop sent; the run has not ended yet */
  stopPending: boolean;
};
