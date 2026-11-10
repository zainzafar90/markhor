import { use, useRef, useState, type ReactElement, type ReactNode } from "react";

import { FileLinksContext } from "../../../file-links/file-links-context.ts";
import type { FileRef } from "../../../file-links/file-link-scan.ts";
import { copyText } from "../../../ui/browser-copy.ts";
import { Menu } from "../../../ui/menu.tsx";
import { diffMenuItems } from "./diff-file-menu-items.ts";
import type { Viewed } from "../diff-file-actions.tsx";

/* menu key and Shift+F10 fire contextmenu too */
export function DiffFileMenu(props: {
  path: string;
  fileRef: FileRef | null;
  deleted: boolean;
  viewed?: Viewed;
  className: string;
  children: ReactNode;
}): ReactElement {
  const links = use(FileLinksContext);
  const anchor = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(false);
  const { fileRef, viewed } = props;
  const items = diffMenuItems({
    path: props.path,
    copy: () => void copyText(props.path),
    editor: links && fileRef && !props.deleted ? () => links.openEditor(fileRef) : null,
    viewed: viewed ? { on: viewed.on, toggle: () => viewed.onChange(!viewed.on) } : null,
  });

  return (
    <div
      ref={anchor}
      className={props.className}
      onContextMenu={(event) => {
        event.preventDefault();
        setOpen(true);
      }}
    >
      {props.children}
      {open && (
        <Menu
          label={`Actions for ${props.path}`}
          items={items}
          anchor={anchor}
          align="start"
          onClose={() => setOpen(false)}
        />
      )}
    </div>
  );
}
