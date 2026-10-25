import { use, type MouseEvent, type ReactElement, type ReactNode } from "react";

import type { FileRef } from "./file-link-scan.ts";
import { FileLinksContext } from "./file-links-context.ts";
import { isTouchOnly } from "./touch-device.ts";

function modifierName(): string {
  return /Mac|iPhone|iPad/.test(navigator.userAgent) ? "Cmd" : "Ctrl";
}

function hint(ref: FileRef): string {
  const where = ref.line === null ? ref.path : `${ref.path}, line ${ref.line}`;

  return isTouchOnly() ? `Open ${where}` : `Open ${where} (${modifierName()}-click: editor)`;
}

/* click opens the viewer; cmd or ctrl opens the editor */
export function FileLink(props: {
  fileRef: FileRef;
  className?: string;
  children: ReactNode;
}): ReactElement {
  const links = use(FileLinksContext);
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

  return (
    <button
      type="button"
      className={props.className ? `file-link ${props.className}` : "file-link"}
      title={hint(fileRef)}
      onClick={onClick}
    >
      {props.children}
    </button>
  );
}
