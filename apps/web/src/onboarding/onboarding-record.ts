import type { SettingStorage } from "../settings/device-storage.ts";
import { writeKey } from "../settings/device-setting-store.ts";
import { isStepId, type StepId } from "./onboarding-steps.ts";

export const ONBOARDING_KEY = "markhor.onboarding";

const VERSION = 1;

export type RecordStorage = SettingStorage;

/* running with neither mark: written before runs were marked, so unknown */
export type OnboardingRecord =
  | { kind: "none" }
  | { kind: "running"; step: StepId; rerun?: true; auto?: true; seen?: true }
  | { kind: "done"; seen?: true }
  | { kind: "unreadable" };

export type SavedRecord = Exclude<OnboardingRecord, { kind: "none" | "unreadable" }>;

function parseRecord(raw: string): OnboardingRecord {
  const value: unknown = JSON.parse(raw);

  if (typeof value !== "object" || value === null || Reflect.get(value, "v") !== VERSION) {
    return { kind: "unreadable" };
  }

  const state = Reflect.get(value, "state");
  const step = Reflect.get(value, "step");

  /* seen: keys card shows once */
  const seen = Reflect.get(value, "seen") === true && { seen: true as const };

  if (state === "done") {
    return { kind: "done", ...seen };
  }

  if (state !== "running" || !isStepId(step)) {
    return { kind: "unreadable" };
  }

  const mark =
    Reflect.get(value, "rerun") === true
      ? { rerun: true as const }
      : Reflect.get(value, "auto") === true && { auto: true as const };

  return { kind: "running", step, ...mark, ...seen };
}

/* only these may be finished without asking the user */
export function isAutomatic(record: OnboardingRecord): boolean {
  return record.kind === "none" || (record.kind === "running" && record.auto === true);
}

export function readRecord(storage: RecordStorage | null): OnboardingRecord {
  if (storage === null) {
    return { kind: "unreadable" };
  }

  try {
    const raw = storage.getItem(ONBOARDING_KEY);

    return raw === null ? { kind: "none" } : parseRecord(raw);
  } catch (error) {
    console.warn("markhor: onboarding record unreadable", error);
    return { kind: "unreadable" };
  }
}

/* false: this browser would not save it */
export function writeRecord(storage: RecordStorage | null, record: SavedRecord): boolean {
  const body =
    record.kind === "done"
      ? { v: VERSION, state: "done" }
      : { v: VERSION, state: "running", step: record.step, rerun: record.rerun, auto: record.auto };

  return writeKey(storage, ONBOARDING_KEY, JSON.stringify({ ...body, seen: record.seen }));
}
