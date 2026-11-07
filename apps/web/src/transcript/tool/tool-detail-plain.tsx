import { useMemo, type ReactElement } from "react";

import { LinkedText } from "../../file-links/linked-text.tsx";
import { ToolOutput, type ToolBlockData } from "./tool-detail-output.tsx";
import { plainShowsOutput } from "./tool-find-hidden.ts";
import { maskToolBody } from "./tool-secret-mask.ts";

/* today's body: raw input, then output */
export function ToolDetailPlain(props: {
  block: ToolBlockData;
  outputDrawn?: boolean;
}): ReactElement {
  const { block, outputDrawn = false } = props;
  const { input_preview, output_preview } = block;
  const { input, output } = useMemo(
    () => maskToolBody({ input_preview, output_preview }),
    [input_preview, output_preview],
  );

  return (
    <div className="tool-body">
      <p className="tool-label">Input</p>
      <pre className="tool-pre" data-find-text="">
        <LinkedText text={input} />
      </pre>
      {output !== null && plainShowsOutput(output, outputDrawn) && (
        <>
          <p className="tool-label">Output</p>
          <ToolOutput block={block} output={output} />
        </>
      )}
    </div>
  );
}
