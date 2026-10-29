import type { OnboardingRecord, SavedRecord } from "./onboarding-record.ts";

export function keysSeen(record: OnboardingRecord): boolean {
  return "keysSeen" in record && record.keysSeen === true;
}

/* the same record, with the keys card marked as seen */
export function markKeysSeen(record: OnboardingRecord): SavedRecord | null {
  if (record.kind === "running" || record.kind === "done") {
    return { ...record, keysSeen: true };
  }

  return null;
}
