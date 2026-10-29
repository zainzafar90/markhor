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
  unsaved(): boolean;
  subscribe(listener: () => void): () => void;
  save(record: SavedRecord): void;
  /* run setup again, from welcome */
  restart(): void;
};

/* memory leads only after a refused write */
export function createOnboardingStore(storage: RecordStorage | null): OnboardingStore {
  let held: SavedRecord | null = null;
  const store = createDeviceStore<OnboardingRecord>(() => held ?? readRecord(storage));

  /* the keys card stays seen across every later save */
  function save(next: SavedRecord): void {
    const prior = store.get();
    const record =
      "keysSeen" in prior && prior.keysSeen ? { ...next, keysSeen: true as const } : next;

    held = writeRecord(storage, record) ? null : record;
    store.refresh();
  }

  return {
    get: store.get,
    unsaved: () => held !== null,
    subscribe: store.subscribe,
    save,
    restart: () => save({ kind: "running", step: "welcome", rerun: true }),
  };
}
