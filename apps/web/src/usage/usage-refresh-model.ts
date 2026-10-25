import { exactTime } from "../conversations/relative-time.ts";

export type RefreshState = {
  isError: boolean;
  isFetching: boolean;
  isPaused: boolean;
  isPlaceholderData: boolean;
  error: Error | null;
};

export type RefreshLine = { failed: boolean; text: string };

/* 0: placeholder data, not a real time */
export function updatedText(updatedAt: number | null): string | null {
  if (updatedAt === null || updatedAt <= 0) {
    return null;
  }

  return exactTime(new Date(updatedAt).toISOString());
}

export function refreshLine(
  state: RefreshState,
  updatedAt: number | null,
  shown: string,
): RefreshLine {
  const updated = updatedText(updatedAt);
  const showing = updated === null ? "" : ` Showing ${shown} from ${updated}.`;

  if (state.isError) {
    return {
      failed: true,
      text: `Couldn't refresh: ${state.error?.message ?? "unknown error"}.${showing}`,
    };
  }

  if (state.isPaused) {
    return { failed: false, text: `Offline: loading waits for the connection.${showing}` };
  }

  if (state.isPlaceholderData) {
    return { failed: false, text: `Loading…${showing}` };
  }

  if (state.isFetching) {
    return { failed: false, text: "Refreshing…" };
  }

  return { failed: false, text: updated === null ? "Not loaded yet" : `Updated ${updated}` };
}
