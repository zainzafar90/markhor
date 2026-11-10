import { useEffect, useState } from "react";

import { desktopPrefsPart, problemText, withPatch, type DesktopPrefs } from "./desktop-prefs.ts";

type Loaded = { prefs: DesktopPrefs | null; problem: string | null };

export function useDesktopPrefs(): Loaded & { change(patch: Partial<DesktopPrefs>): void } {
  const [state, setState] = useState<Loaded>({ prefs: null, problem: null });

  useEffect(() => {
    desktopPrefsPart()
      ?.read()
      .then(
        (prefs) => setState({ prefs, problem: null }),
        (error: unknown) => setState({ prefs: null, problem: problemText(error) }),
      );
  }, []);

  function change(patch: Partial<DesktopPrefs>): void {
    const part = desktopPrefsPart();

    if (part === null || state.prefs === null) {
      return;
    }

    part.write(withPatch(state.prefs, patch)).then(
      (prefs) => setState({ prefs, problem: null }),
      (error: unknown) => setState({ prefs: state.prefs, problem: problemText(error) }),
    );
  }

  return { ...state, change };
}
