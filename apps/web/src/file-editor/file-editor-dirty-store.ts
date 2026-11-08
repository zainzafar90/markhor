/* one editor is open at a time */
let dirty = false;

const listeners = new Set<() => void>();

export function editorDirty(): boolean {
  return dirty;
}

export function setEditorDirty(next: boolean): void {
  if (dirty === next) {
    return;
  }

  dirty = next;
  listeners.forEach((listener) => listener());
}

export function subscribeEditorDirty(listener: () => void): () => void {
  listeners.add(listener);

  return () => {
    listeners.delete(listener);
  };
}
