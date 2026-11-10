import { useEffect, useState } from "react";

import { loadMoreThemes, moreThemesLoaded, namedThemes } from "./theme-named.ts";
import type { Theme } from "./theme-roles.ts";

type NamedThemes = { themes: readonly Theme[]; settled: boolean };

/* settled: extra chunk loaded or failed */
export function useNamedThemeLoad(): NamedThemes {
  const [state, setState] = useState<NamedThemes>(() => ({
    themes: namedThemes(),
    settled: moreThemesLoaded(),
  }));

  useEffect(() => {
    let live = true;

    loadMoreThemes()
      .then(() => live && setState({ themes: namedThemes(), settled: true }))
      .catch((error: unknown) => {
        console.warn("theme: extra palettes failed to load", error);
        if (live) {
          setState((now) => ({ ...now, settled: true }));
        }
      });

    return () => {
      live = false;
    };
  }, []);

  return state;
}

/* core themes now; all once extra chunk loads */
export function useNamedThemes(): readonly Theme[] {
  return useNamedThemeLoad().themes;
}
