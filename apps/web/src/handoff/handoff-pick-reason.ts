export const WAIT_FOR_TURN = "Wait for the turn to end, or Stop it";

export function switchBlockedReason(input: {
  offline: string | null;
  busy: boolean;
}): string | null {
  if (input.offline !== null) {
    return input.offline;
  }

  return input.busy ? WAIT_FOR_TURN : null;
}
