import type { OnboardingRecord, SavedRecord } from "./onboarding-record.ts";

export function keysSeen(record: OnboardingRecord): boolean {
  return "seen" in record && record.seen === true;
}

export function markKeysSeen(record: OnboardingRecord): SavedRecord | null {
  if (record.kind === "running" || record.kind === "done") {
    return { ...record, seen: true };
  }

  return null;
}
