/* an index out of range is a bug here, never a default */
export function at<T>(list: readonly T[], index: number): T {
  const value = list[index];

  if (value === undefined) {
    throw new Error(`qr: index ${index} is outside 0..${list.length - 1}`);
  }

  return value;
}
