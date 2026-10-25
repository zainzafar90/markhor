import type { PaletteMenu } from "./palette-item.ts";

type Spot = { readonly query: string; readonly active: number };

/* the root spot survives a submenu round trip */
export type PaletteNav = Spot & { readonly menu: PaletteMenu; readonly root: Spot | null };

export const START_NAV: PaletteNav = { menu: "root", query: "", active: 0, root: null };

export function typeQuery(nav: PaletteNav, query: string): PaletteNav {
  return { ...nav, query, active: 0 };
}

export function moveActive(nav: PaletteNav, active: number): PaletteNav {
  return nav.active === active ? nav : { ...nav, active };
}

export function openMenu(nav: PaletteNav, menu: Exclude<PaletteMenu, "root">): PaletteNav {
  return { menu, query: "", active: 0, root: nav.root ?? { query: nav.query, active: nav.active } };
}

export function goBack(nav: PaletteNav): PaletteNav {
  if (nav.menu === "root") {
    return nav;
  }

  return { menu: "root", query: nav.root?.query ?? "", active: nav.root?.active ?? 0, root: null };
}

export type EscapeOutcome = { kind: "back"; nav: PaletteNav } | { kind: "close" };

/* Escape leaves a submenu before it closes */
export function escapeFrom(nav: PaletteNav): EscapeOutcome {
  return nav.menu === "root" ? { kind: "close" } : { kind: "back", nav: goBack(nav) };
}
