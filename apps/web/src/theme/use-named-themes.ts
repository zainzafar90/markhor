import { useEffect, useState } from "react";

import { loadMoreThemes, namedThemes } from "./theme-named.ts";
import type { Theme } from "./theme-roles.ts";

/* the core themes now, all of them once the extra chunk loads */
export function useNamedThemes(): readonly Theme[] {
  const [themes, setThemes] = useState(namedThemes);

  useEffect(() => {
    let live = true;

    loadMoreThemes()
      .then(() => live && setThemes(namedThemes()))
      .catch((error: unknown) => console.warn("theme: extra palettes failed to load", error));

    return () => {
      live = false;
    };
  }, []);

  return themes;
}
