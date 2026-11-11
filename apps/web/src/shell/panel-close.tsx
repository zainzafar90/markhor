import { useContext, type ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import { PanelTabsContext } from "./panel-tabs.tsx";

export function PanelClose(): ReactElement | null {
  const tabs = useContext(PanelTabsContext);

  if (tabs === null) {
    return null;
  }

  return (
    <button type="button" className="icon-button" aria-label="Close panel" onClick={tabs.close}>
      <CloseIcon size={16} />
    </button>
  );
}
