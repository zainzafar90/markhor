import { createDeviceStore } from "../settings/device-setting-store.ts";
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
  let held: SavedRecord | null = null;
  const store = createDeviceStore<OnboardingRecord>(() => held ?? readRecord(storage));

  function save(record: SavedRecord): void {
    held = record;
    writeRecord(storage, record);
    store.refresh();
  }

  return {
    get: store.get,
    subscribe: store.subscribe,
    save,
    restart: () => save({ kind: "running", step: "welcome", rerun: true }),
  };
}
