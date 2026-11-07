import { useMemo, type ReactElement } from "react";

import { withoutSecrets } from "../../errors/error-secrets.ts";
import { LinkedText } from "../../file-links/linked-text.tsx";
import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";
import { previewField } from "../activity/activity-text.ts";
import { ToolOutput, type ToolBlockData } from "./tool-detail-output.tsx";

function commandOf(block: ToolBlockData): string {
  const full = previewField(block.input_preview, ["command"]) ?? toolFactsOf(block).target ?? "";

  return withoutSecrets(full);
}

/* the command as typed, then what it printed */
export function ToolDetailCommand(props: { block: ToolBlockData }): ReactElement {
  const { block } = props;
  const command = useMemo(() => commandOf(block), [block]);
  const output = useMemo(
    () => (block.output_preview === null ? null : withoutSecrets(block.output_preview)),
    [block.output_preview],
  );

  return (
    <div className="tool-body">
      <pre className="tool-pre tool-shell" data-find-text="">
        <span className="tool-prompt" aria-hidden="true">
          ${" "}
        </span>
        <LinkedText text={command} />
      </pre>
      {output !== null && output !== "" && <ToolOutput block={block} output={output} />}
    </div>
  );
}
