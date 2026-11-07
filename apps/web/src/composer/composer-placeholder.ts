import { DECLINE_HINT } from "../approvals/approval-feedback.ts";

/* a waiting approval turns Send into decline-with-feedback */
export function composerPlaceholder(state: {
  declining: boolean;
  running: boolean;
  agent: string;
}): string {
  if (state.declining) {
    return DECLINE_HINT;
  }

  return state.running ? "Queue a follow-up…" : `Message ${state.agent}…`;
}
