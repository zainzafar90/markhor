import { useEffect, useSyncExternalStore } from "react";

import { editorDirty, setEditorDirty, subscribeEditorDirty } from "./file-editor-dirty-store.ts";

export function useFileDirty(
  dirty: boolean,
  onChange: ((dirty: boolean) => void) | undefined,
): void {
  useEffect(() => {
    onChange?.(dirty);
    setEditorDirty(dirty);

    return () => {
      onChange?.(false);
      setEditorDirty(false);
    };
  }, [dirty, onChange]);
}

export function useAnyEditorDirty(): boolean {
  return useSyncExternalStore(subscribeEditorDirty, editorDirty);
}
