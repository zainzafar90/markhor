import type { ReactElement } from "react";

import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import { keyRows } from "./onboarding-keys-card-model.ts";

/* shown once; the keys come from the live bindings, so a remap shows here */
export function OnboardingKeysCard(props: { onSeen(): void }): ReactElement {
  const rows = keyRows({
    jump: useShortcutHint("chat.jump.1"),
    nextUp: useShortcutHint("chat.next-up"),
    palette: useShortcutHint("palette.open"),
  });

  return (
    <section className="onboarding-keys" aria-label="Four keys worth knowing">
      <div className="onboarding-keys-head">
        <span className="onboarding-keys-title">Four keys worth knowing</span>
        <span className="onboarding-hint-text">shown once</span>
        <button type="button" className="button quiet small" onClick={props.onSeen}>
          Got it
        </button>
      </div>
      <dl className="onboarding-keys-grid">
        {rows.map((row) => (
          <div key={row.cap}>
            <dt>
              <span className="kbd">{row.cap}</span>
            </dt>
            <dd>{row.what}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
