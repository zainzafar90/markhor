import { use, useRef, useState, type MouseEvent, type ReactElement, type ReactNode } from "react";

import type { FileRef } from "./file-link-scan.ts";
import { FileLinksContext } from "./file-links-context.ts";
import { Menu } from "../ui/menu.tsx";
import {
  listInstalledEditors,
  offeredEditors,
  type InstalledEditors,
} from "./open-in/editor-installed.ts";
import { openInItems } from "./open-in/open-in-items.ts";
import { isTouchOnly } from "./touch-device.ts";

function modifierName(): string {
  return /Mac|iPhone|iPad/.test(navigator.userAgent) ? "Cmd" : "Ctrl";
}

function hint(ref: FileRef): string {
  const where = ref.line === null ? ref.path : `${ref.path}, line ${ref.line}`;

  return isTouchOnly() ? `Open ${where}` : `Open ${where} (${modifierName()}-click: editor)`;
}

export function FileLink(props: {
  fileRef: FileRef;
  className?: string;
  children: ReactNode;
}): ReactElement {
  const links = use(FileLinksContext);
  const anchor = useRef<HTMLButtonElement>(null);
  const [menu, setMenu] = useState(false);
  const [installed, setInstalled] = useState<InstalledEditors>(null);
  const { fileRef } = props;

  if (links === null) {
    return <>{props.children}</>;
  }

  function onClick(event: MouseEvent): void {
    event.preventDefault();

    if (event.metaKey || event.ctrlKey) {
      links?.openEditor(fileRef);
    } else {
      links?.openViewer(fileRef);
    }
  }

  /* touch has no right click; keep native menu */
  function onContextMenu(event: MouseEvent): void {
    if (!isTouchOnly()) {
      event.preventDefault();
      void listInstalledEditors().then((found) => {
        setInstalled(found);
        setMenu(true);
      });
    }
  }

  return (
    <>
      <button
        ref={anchor}
        type="button"
        className={props.className ? `file-link ${props.className}` : "file-link"}
        title={hint(fileRef)}
        {...links.prefetch(fileRef)}
        onClick={onClick}
        onContextMenu={onContextMenu}
      >
        {props.children}
      </button>
      {menu && (
        <Menu
          label={`Open ${fileRef.path} in`}
          items={openInItems({
            viewer: () => links?.openViewer(fileRef),
            editor: (editor) => links?.openEditor(fileRef, editor),
            offered: offeredEditors(installed),
          })}
          anchor={anchor}
          align="start"
          onClose={() => setMenu(false)}
        />
      )}
    </>
  );
}
