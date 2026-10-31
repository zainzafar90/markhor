import { useEffect, useState } from "react";

export const FLASH_MS = 1_500;

type Flash<T> = { value: T; ms: number } | null;

/* a value that clears itself after a moment */
export function useFlash<T>(): [T | null, (value: T, ms?: number) => void] {
  const [flash, setFlash] = useState<Flash<T>>(null);

  useEffect(() => {
    if (flash === null) {
      return;
    }

    const timer = window.setTimeout(() => setFlash(null), flash.ms);

    return () => window.clearTimeout(timer);
  }, [flash]);

  return [flash?.value ?? null, (value, ms = FLASH_MS) => setFlash({ value, ms })];
}
