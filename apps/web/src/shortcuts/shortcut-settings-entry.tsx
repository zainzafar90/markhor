import { lazy, Suspense, useId, useState, type ReactElement } from "react";

import { isTouchOnly } from "../file-links/touch-device.ts";

const ShortcutPage = lazy(() =>
  import("./shortcut-page.tsx").then((module) => ({ default: module.ShortcutPage })),
);

/* a phone has no keyboard; an iPad with one still gets it */
export function ShortcutSettingsEntry(): ReactElement | null {
  const titleId = useId();
  const [open, setOpen] = useState(false);

  if (isTouchOnly()) {
    return (
      <section aria-labelledby={titleId}>
        <h3 id={titleId} className="sidebar-section-title">
          Shortcuts
        </h3>
        <p className="sidebar-note">
          Keyboard shortcuts need a hardware keyboard. Connect one to edit them.
        </p>
      </section>
    );
  }

  return (
    <section aria-labelledby={titleId}>
      <h3 id={titleId} className="sidebar-section-title">
        Shortcuts
      </h3>
      <button type="button" className="button" onClick={() => setOpen(true)}>
        Edit keyboard shortcuts…
      </button>
      {open && (
        <Suspense fallback={null}>
          <ShortcutPage onClose={() => setOpen(false)} />
        </Suspense>
      )}
    </section>
  );
}
