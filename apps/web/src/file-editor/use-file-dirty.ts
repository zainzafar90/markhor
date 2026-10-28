import { useEffect } from "react";

export function useFileDirty(
  dirty: boolean,
  onChange: ((dirty: boolean) => void) | undefined,
): void {
  useEffect(() => {
    onChange?.(dirty);

    return () => onChange?.(false);
  }, [dirty, onChange]);
}
