import type { SettingStorage } from "../settings/device-storage.ts";
import { writeKey } from "../settings/device-setting-store.ts";
import { isStepId, type StepId } from "./onboarding-steps.ts";

export const ONBOARDING_KEY = "zenro.onboarding";

const VERSION = 1;

export type RecordStorage = SettingStorage;

/* running with neither mark: written before runs were marked, so unknown */
export type OnboardingRecord =
  | { kind: "none" }
  | { kind: "running"; step: StepId; rerun?: true; auto?: true }
  | { kind: "done" }
  | { kind: "unreadable" };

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

export type SavedRecord = Exclude<OnboardingRecord, { kind: "none" | "unreadable" }>;

function parseRecord(raw: string): OnboardingRecord {
  const value: unknown = JSON.parse(raw);

  if (typeof value !== "object" || value === null || Reflect.get(value, "v") !== VERSION) {
    return { kind: "unreadable" };
  }

  const state = Reflect.get(value, "state");
  const step = Reflect.get(value, "step");

  if (state === "done") {
    return { kind: "done" };
  }

  if (state !== "running" || !isStepId(step)) {
    return { kind: "unreadable" };
  }

  if (Reflect.get(value, "rerun") === true) {
    return { kind: "running", step, rerun: true };
  }

  return Reflect.get(value, "auto") === true
    ? { kind: "running", step, auto: true }
    : { kind: "running", step };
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
    console.warn("zenro: onboarding record unreadable", error);
    return { kind: "unreadable" };
  }
}

/* false: this browser would not save it */
export function writeRecord(storage: RecordStorage | null, record: SavedRecord): boolean {
  const body =
    record.kind === "done"
      ? { v: VERSION, state: "done" }
      : { v: VERSION, state: "running", step: record.step, rerun: record.rerun, auto: record.auto };

  return writeKey(storage, ONBOARDING_KEY, JSON.stringify(body));
}
