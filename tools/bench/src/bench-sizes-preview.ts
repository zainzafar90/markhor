/* S40: how many of each measurement a run takes */
export type PreviewSizes = {
  openCycles: number;
  signInCycles: number;
  overheadRequests: number;
  assetRounds: number;
  echoSamples: number;
  scans: number;
  idleSeconds: number;
  connectionsPerSlot: number;
};

export const PREVIEW_FULL: PreviewSizes = {
  openCycles: 20,
  signInCycles: 100,
  overheadRequests: 400,
  assetRounds: 5,
  echoSamples: 200,
  scans: 15,
  idleSeconds: 5,
  connectionsPerSlot: 10,
};

export const PREVIEW_QUICK: PreviewSizes = {
  openCycles: 8,
  signInCycles: 40,
  overheadRequests: 150,
  assetRounds: 3,
  echoSamples: 60,
  scans: 6,
  idleSeconds: 3,
  connectionsPerSlot: 10,
};

export function previewSizes(quick: boolean): PreviewSizes {
  return quick ? PREVIEW_QUICK : PREVIEW_FULL;
}
