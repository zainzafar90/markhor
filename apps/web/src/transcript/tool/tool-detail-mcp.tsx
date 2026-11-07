import { useMemo, type ReactElement } from "react";

import { withoutSecrets } from "../../errors/error-secrets.ts";
import { isRecord } from "../../contract/contract-reader.ts";
import { ToolDetailPlain } from "./tool-detail-plain.tsx";
import { ToolOutput, type ToolBlockData } from "./tool-detail-output.tsx";
import { maskedArgs } from "./tool-secret-mask.ts";

type Arg = { key: string; value: string };

function shown(value: unknown): string {
  return typeof value === "string" ? value : JSON.stringify(value);
}

/* Codex nests arguments; Claude's input is them */
function argsOf(preview: string): Arg[] | null {
  try {
    const parsed: unknown = JSON.parse(preview);

    if (!isRecord(parsed)) {
      return null;
    }

    const nested = parsed["arguments"];
    const source = isRecord(nested) ? nested : parsed;

    return Object.entries(maskedArgs(source)).map(([key, value]) => ({
      key,
      value: withoutSecrets(shown(value)),
    }));
  } catch {
    /* a cut preview is not JSON */
    return null;
  }
}

/* arguments as rows, then output */
export function ToolDetailMcp(props: { block: ToolBlockData }): ReactElement {
  const { block } = props;
  const args = useMemo(() => argsOf(block.input_preview), [block.input_preview]);
  const output = useMemo(
    () => (block.output_preview === null ? null : withoutSecrets(block.output_preview)),
    [block.output_preview],
  );

  if (args === null) {
    return <ToolDetailPlain block={block} />;
  }

  return (
    <div className="tool-body">
      {args.length > 0 && (
        <dl className="tool-args" data-find-text="">
          {args.map((arg) => (
            <div key={arg.key} className="tool-arg">
              <dt>{arg.key}</dt>
              <dd>{arg.value}</dd>
            </div>
          ))}
        </dl>
      )}
      {output !== null && output !== "" && <ToolOutput block={block} output={output} />}
    </div>
  );
}
