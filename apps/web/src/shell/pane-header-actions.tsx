import type { ReactElement, ReactNode } from "react";

import { FolderSearchIcon, ShareIcon } from "../art/icon.tsx";
import { SearchIcon } from "../conversations/sidebar-rail.tsx";
import { FIND_BUTTON_ID } from "../find/find-button.ts";
import { SHARE_BUTTON_ID } from "../share/share-open.ts";
import { withHint } from "../shortcuts/shortcut-hint.ts";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import { Tooltip } from "../ui/tooltip.tsx";
import { HeaderOverflow } from "./pane-header-overflow.tsx";

export function HeaderActions(props: {
  onFind?: () => void;
  onSearchProject?: () => void;
  onShare?: () => void;
  children?: ReactNode;
}): ReactElement | null {
  const findHint = useShortcutHint("find.chat");
  const searchHint = useShortcutHint("search.project");

  if (!props.children && !props.onFind && !props.onSearchProject && !props.onShare) {
    return null;
  }

  return (
    <HeaderOverflow>
      {props.children}
      {props.onFind && (
        <Tooltip label={withHint("Find in chat", findHint)}>
          <button
            id={FIND_BUTTON_ID}
            type="button"
            className="icon-button"
            aria-label="Find in chat"
            aria-keyshortcuts={findHint?.aria}
            onClick={props.onFind}
          >
            <SearchIcon />
          </button>
        </Tooltip>
      )}
      {props.onSearchProject && (
        <Tooltip label={withHint("Search the project", searchHint)}>
          <button
            type="button"
            className="icon-button"
            aria-label="Search the project"
            aria-keyshortcuts={searchHint?.aria}
            onClick={props.onSearchProject}
          >
            <FolderSearchIcon />
          </button>
        </Tooltip>
      )}
      {props.onShare && (
        <Tooltip label="Share…">
          <button
            id={SHARE_BUTTON_ID}
            type="button"
            className="icon-button"
            aria-label="Share…"
            aria-haspopup="dialog"
            onClick={props.onShare}
          >
            <ShareIcon />
          </button>
        </Tooltip>
      )}
    </HeaderOverflow>
  );
}
