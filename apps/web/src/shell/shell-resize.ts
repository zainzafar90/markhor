export function shellResizeWidth(
  wanted: number,
  minimum: number,
  maximum: number,
  available: number,
  chatFloor: number,
  otherColumns: number,
): number {
  const budget = Math.max(0, Math.min(maximum, available - chatFloor - otherColumns));

  return Math.min(budget, Math.max(minimum, wanted));
}
