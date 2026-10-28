/* why the last start or stop failed, per chat */
const errors = new Map<string, string>();
const listeners = new Set<() => void>();
const MAX_ERRORS = 100;

function notify(): void {
  listeners.forEach((listener) => listener());
}

export function setLaunchError(conversationId: string, message: string | null): void {
  if (message === null) {
    errors.delete(conversationId);
  } else {
    errors.delete(conversationId);
    errors.set(conversationId, message);

    const oldest = errors.keys().next().value;

    if (errors.size > MAX_ERRORS && oldest !== undefined) {
      errors.delete(oldest);
    }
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
