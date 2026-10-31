export const REVIEW_BUSY = "Wait for the review to finish submitting or discarding.";

export function reviewEditBlock(ready: boolean, posting: boolean): string | null {
  if (posting) {
    return REVIEW_BUSY;
  }

  return ready ? null : "Reading your saved review. Try again in a moment.";
}
