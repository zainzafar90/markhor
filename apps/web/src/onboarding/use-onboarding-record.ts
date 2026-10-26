import { useSyncExternalStore } from "react";

import { deviceStorage } from "../settings/device-storage.ts";
import type { OnboardingRecord } from "./onboarding-record.ts";
import { createOnboardingStore } from "./onboarding-store.ts";

export const onboardingStore = createOnboardingStore(deviceStorage());

export function useOnboardingRecord(): OnboardingRecord {
  return useSyncExternalStore(onboardingStore.subscribe, onboardingStore.get);
}
