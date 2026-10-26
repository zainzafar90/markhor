/* S55: turns in the preview chat, blocks in the export chat, then samples */
export type ShareSizes = {
  previewTurns: number;
  exportBlocks: number;
  previewSamples: number;
  exportSamples: number;
};

export const SHARE_FULL: ShareSizes = {
  previewTurns: 1_000,
  exportBlocks: 10_000,
  previewSamples: 20,
  exportSamples: 5,
};

export const SHARE_QUICK: ShareSizes = {
  ...SHARE_FULL,
  previewSamples: 10,
  exportSamples: 3,
};
