import { Suspense, useId, useState, type ReactElement } from "react";
import { lazyPane } from "../../ui/lazy-pane.tsx";

const WorktreeSettingsDialog = lazyPane(
  () => import("./worktree-settings-dialog.tsx"),
  (module) => module.WorktreeSettingsDialog,
);

export function WorktreeSettingsEntry(): ReactElement {
  const titleId = useId();
  const [open, setOpen] = useState(false);

  return (
    <section aria-labelledby={titleId}>
      <h3 id={titleId} className="sidebar-section-title">
        Worktrees
      </h3>
      <button type="button" className="button" onClick={() => setOpen(true)}>
        Branches, folder and cleanup…
      </button>
      {open && (
        <Suspense fallback={null}>
          <WorktreeSettingsDialog onClose={() => setOpen(false)} />
        </Suspense>
      )}
    </section>
  );
}
