import { useId, useState, type ReactElement } from "react";

import { WorktreeSettingsDialog } from "./worktree-settings-dialog.tsx";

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
      {open && <WorktreeSettingsDialog onClose={() => setOpen(false)} />}
    </section>
  );
}
