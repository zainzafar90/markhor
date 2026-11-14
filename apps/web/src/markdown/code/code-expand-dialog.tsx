import type { ReactElement } from "react";

import { ModalDialog } from "../../shell/modal-dialog.tsx";
import type { CodeLine } from "../parse/markdown-tree.ts";
import { CodeLines } from "./markdown-code-view.tsx";

export function CodeExpandDialog(props: {
  title: string;
  lines: readonly CodeLine[];
  onClose(): void;
}): ReactElement {
  return (
    <ModalDialog title={props.title} onClose={props.onClose} wide>
      <pre className="md-code-pre md-code-expanded" tabIndex={0}>
        <code>
          <CodeLines lines={props.lines} />
        </code>
      </pre>
    </ModalDialog>
  );
}
