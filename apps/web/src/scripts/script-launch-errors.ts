/* why the last start or stop failed, per chat */
const errors = new Map<string, string>();
const listeners = new Set<() => void>();

function notify(): void {
  listeners.forEach((listener) => listener());
}

export function setLaunchError(conversationId: string, message: string | null): void {
  if (message === null) {
    errors.delete(conversationId);
  } else {
    errors.set(conversationId, message);
  }

  notify();
}

export function launchError(conversationId: string): string | null {
  return errors.get(conversationId) ?? null;
}

export function subscribeLaunchErrors(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}
