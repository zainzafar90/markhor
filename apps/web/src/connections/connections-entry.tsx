import { useId, type ReactElement } from "react";

import { useSidebarActions } from "../conversations/sidebar-actions.ts";

/* the page itself is a view, not part of the sidebar */
export function ConnectionsEntry(): ReactElement {
  const titleId = useId();
  const actions = useSidebarActions();

  return (
    <section aria-labelledby={titleId}>
      <h3 id={titleId} className="sidebar-section-title">
        Connections
      </h3>
      <button
        type="button"
        className="button"
        onClick={() => actions.openView({ kind: "connections" })}
      >
        Servers and devices…
      </button>
    </section>
  );
}
