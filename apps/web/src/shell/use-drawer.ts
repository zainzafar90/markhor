import { useCallback, useEffect, useMemo, useState, useSyncExternalStore } from "react";

const PHONE_QUERY = "(max-width: 640px)";

export function useIsPhone(): boolean {
  return useSyncExternalStore(
    (listener) => {
      const query = window.matchMedia(PHONE_QUERY);
      query.addEventListener("change", listener);
      return () => query.removeEventListener("change", listener);
    },
    () => window.matchMedia(PHONE_QUERY).matches,
  );
}

/* the phone drawer; Escape closes it */
export function useDrawer(): { open: boolean; setOpen(open: boolean): void; close(): void } {
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);

  useEffect(() => {
    if (!open) {
      return;
    }

    const onKey = (event: KeyboardEvent): void => {
      if (event.key === "Escape") {
        setOpen(false);
      }
    };

    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open]);

  return useMemo(() => ({ open, setOpen, close }), [open, close]);
}
