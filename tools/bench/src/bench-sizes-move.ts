export type MoveSizes = {
  turns: number;
  files: number;
  fileMib: number;
  previewSamples: number;
};

export const MOVE_FULL: MoveSizes = {
  turns: 1_000,
  files: 4,
  fileMib: 5,
  previewSamples: 20,
};

export const MOVE_QUICK: MoveSizes = {
  ...MOVE_FULL,
  previewSamples: 10,
};
