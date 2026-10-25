import { useSyncExternalStore } from "react";

/* keep in step with the CSS media queries */
export const PHONE_MAX_PX = 640;
export const SIDEBAR_COLUMN_MIN_PX = 1024;
export const PANEL_COLUMN_MIN_PX = 1120;
export const DIFF_COLUMN_MIN_PX = 1280;

/* phone: bottom sheet; medium: side sheet; wide: column */
export type PanelWidth = "phone" | "medium" | "wide";

export type DrawerScope = "phone" | "medium";

const PHONE_QUERY = `(max-width: ${PHONE_MAX_PX}px)`;
const SIDEBAR_COLUMN_QUERY = `(min-width: ${SIDEBAR_COLUMN_MIN_PX}px)`;
const PANEL_COLUMN_QUERY = `(min-width: ${PANEL_COLUMN_MIN_PX}px)`;

const lists = new Map<string, MediaQueryList>();

function listFor(query: string): MediaQueryList {
  const known = lists.get(query);

  if (known) {
    return known;
  }

  const list = window.matchMedia(query);

  lists.set(query, list);
  return list;
}

function useMediaMatch(query: string): boolean {
  return useSyncExternalStore(
    (listener) => {
      const list = listFor(query);

      list.addEventListener("change", listener);
      return () => list.removeEventListener("change", listener);
    },
    () => listFor(query).matches,
  );
}

export function usePanelWidth(): PanelWidth {
  const phone = useMediaMatch(PHONE_QUERY);
  const column = useMediaMatch(PANEL_COLUMN_QUERY);

  if (phone) {
    return "phone";
  }

  return column ? "wide" : "medium";
}

/* null where the conversation list is a column */
export function useDrawerScope(): DrawerScope | null {
  const phone = useMediaMatch(PHONE_QUERY);
  const column = useMediaMatch(SIDEBAR_COLUMN_QUERY);

  if (phone) {
    return "phone";
  }

  return column ? null : "medium";
}
