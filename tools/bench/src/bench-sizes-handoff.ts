/* S50: turns in the chat, pick samples, first-send rounds */
export type HandoffSizes = {
  turns: number;
  pickSamples: number;
  sendRounds: number;
};

export const HANDOFF_FULL: HandoffSizes = {
  turns: 1_000,
  pickSamples: 20,
  sendRounds: 5,
};

export const HANDOFF_QUICK: HandoffSizes = {
  ...HANDOFF_FULL,
  pickSamples: 10,
  sendRounds: 3,
};
