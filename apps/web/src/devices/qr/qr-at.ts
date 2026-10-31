/* out-of-range index is a bug, never defaulted */
export function at<T>(list: readonly T[], index: number): T {
  const value = list[index];

  if (value === undefined) {
    throw new Error(`qr: index ${index} is outside 0..${list.length - 1}`);
  }

  return value;
}
