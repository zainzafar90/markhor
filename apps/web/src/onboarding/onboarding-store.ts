import {
  readRecord,
  writeRecord,
  type OnboardingRecord,
  type RecordStorage,
  type SavedRecord,
} from "./onboarding-record.ts";

export type OnboardingStore = {
  get(): OnboardingRecord;
  subscribe(listener: () => void): () => void;
  save(record: SavedRecord): void;
  /* run setup again, from welcome */
  restart(): void;
};

/* memory leads: a refused write still moves this page */
export function createOnboardingStore(storage: RecordStorage | null): OnboardingStore {
  const listeners = new Set<() => void>();
  let held: OnboardingRecord | null = null;

  function save(record: SavedRecord): void {
    held = record;
    writeRecord(storage, record);
    listeners.forEach((listener) => listener());
  }

  return {
    get() {
      held ??= readRecord(storage);
      return held;
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    save,
    restart: () => save({ kind: "running", step: "welcome" }),
  };
}
