import { memo, type ReactElement } from "react";

/* shown until the lazy renderer arrives, or when it cannot draw */
export const RichSourceBlock = memo(function RichSourceBlock(props: {
  kind: "diagram" | "math";
  source: string;
}): ReactElement {
  return (
    <figure className="md-code">
      <pre className="md-code-pre" data-rich={props.kind}>
        <code>{props.source}</code>
      </pre>
    </figure>
  );
});
