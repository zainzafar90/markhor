/* S20: turns, fork blocks, samples, fork samples, the S19 repo, files a turn changes */
export type RewindSizes = {
  turns: number;
  forkBlocks: number;
  samples: number;
  forkSamples: number;
  repoFiles: number;
  changedFiles: number;
  fileSamples: number;
};

export const REWIND_FULL: RewindSizes = {
  turns: 1_000,
  forkBlocks: 10_000,
  samples: 20,
  forkSamples: 10,
  repoFiles: 10_000,
  changedFiles: 50,
  fileSamples: 8,
};

export const REWIND_QUICK: RewindSizes = {
  ...REWIND_FULL,
  samples: 10,
  forkSamples: 5,
  fileSamples: 4,
};
