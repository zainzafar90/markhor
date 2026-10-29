import type { OnboardingRecord } from "./onboarding-record.ts";

/* a legacy run stays unmarked until resumed */
export function runMode(record: OnboardingRecord): { rerun?: true; auto?: true } {
  if (record.kind !== "running") {
    return { auto: true };
  }

  if (record.rerun === true) {
    return { rerun: true };
  }

  return record.auto === true ? { auto: true } : {};
}
