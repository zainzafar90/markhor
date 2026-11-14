import { createContext, use } from "react";

import type { LightboxItem } from "../items/lightbox-item.ts";

export type LightboxApi = { open(item: LightboxItem): void };

export const LightboxContext = createContext<LightboxApi | null>(null);

export function useLightbox(): LightboxApi {
  const api = use(LightboxContext);

  if (api === null) {
    throw new Error("useLightbox needs a LightboxProvider above it");
  }

  return api;
}
