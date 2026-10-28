import { at } from "./qr-at.ts";

/* error level M only: a screen is scanned from a short distance */
export type VersionSpec = {
  version: number;
  checkPerBlock: number;
  /* [block count, data bytes per block] */
  groups: readonly (readonly [number, number])[];
  /* centres of the alignment patterns, both axes */
  alignment: readonly number[];
};

const SPECS: readonly VersionSpec[] = [
  { version: 1, checkPerBlock: 10, groups: [[1, 16]], alignment: [] },
  { version: 2, checkPerBlock: 16, groups: [[1, 28]], alignment: [6, 18] },
  { version: 3, checkPerBlock: 26, groups: [[1, 44]], alignment: [6, 22] },
  { version: 4, checkPerBlock: 18, groups: [[2, 32]], alignment: [6, 26] },
  { version: 5, checkPerBlock: 24, groups: [[2, 43]], alignment: [6, 30] },
  { version: 6, checkPerBlock: 16, groups: [[4, 27]], alignment: [6, 34] },
  { version: 7, checkPerBlock: 18, groups: [[4, 31]], alignment: [6, 22, 38] },
  {
    version: 8,
    checkPerBlock: 22,
    groups: [
      [2, 38],
      [2, 39],
    ],
    alignment: [6, 24, 42],
  },
  {
    version: 9,
    checkPerBlock: 22,
    groups: [
      [3, 36],
      [2, 37],
    ],
    alignment: [6, 26, 46],
  },
  {
    version: 10,
    checkPerBlock: 26,
    groups: [
      [4, 43],
      [1, 44],
    ],
    alignment: [6, 28, 50],
  },
];

export const MAX_VERSION = 10;

export function specFor(version: number): VersionSpec {
  return at(SPECS, version - 1);
}

export function sizeOf(version: number): number {
  return version * 4 + 17;
}

export function dataBytesOf(spec: VersionSpec): number {
  return spec.groups.reduce((sum, [count, bytes]) => sum + count * bytes, 0);
}

/* the mode and length header before the bytes */
export function headerBits(version: number): number {
  return 4 + (version >= 10 ? 16 : 8);
}

/* null: no supported version holds this many bytes */
export function chooseVersion(byteLength: number): number | null {
  const fits = SPECS.find(
    (spec) => headerBits(spec.version) + byteLength * 8 <= dataBytesOf(spec) * 8,
  );

  return fits?.version ?? null;
}
