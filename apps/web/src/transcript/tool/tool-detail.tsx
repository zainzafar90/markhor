import { useMemo, type ReactElement } from "react";

import { toolFactsOf } from "../../contract/run/tool-facts-contract.ts";
import { withoutSecrets } from "../../errors/error-secrets.ts";
import { ToolDetailCommand } from "./tool-detail-command.tsx";
import { ToolDetailFile } from "./tool-detail-file.tsx";
import { ToolDetailMcp } from "./tool-detail-mcp.tsx";
import { ToolOutput, type ToolBlockData } from "./tool-detail-output.tsx";
import { ToolDetailPlain } from "./tool-detail-plain.tsx";

function OutputOnly(props: { block: ToolBlockData }): ReactElement {
  const { output_preview } = props.block;
  const output = useMemo(
    () => (output_preview === null ? "" : withoutSecrets(output_preview)),
    [output_preview],
  );

  return (
    <div className="tool-body">
      {output === "" ? (
        <p className="tool-note">No output yet.</p>
      ) : (
        <ToolOutput block={props.block} output={output} />
      )}
    </div>
  );
}

/* mounts only when open */
export function ToolDetail(props: { block: ToolBlockData }): ReactElement {
  const { block } = props;

  switch (toolFactsOf(block).kind) {
    case "command": {
      return <ToolDetailCommand block={block} />;
    }
    case "edit": {
      return <ToolDetailFile block={block} edits />;
    }
    case "read": {
      return <ToolDetailFile block={block} edits={false} />;
    }
    case "search":
    case "web": {
      return <OutputOnly block={block} />;
    }
    case "mcp": {
      return <ToolDetailMcp block={block} />;
    }
    case "agent":
    case "todo":
    case "plan":
    case "other": {
      return <ToolDetailPlain block={block} />;
    }
  }
}
