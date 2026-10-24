import { Fragment, useEffect, useRef, useState, type ReactElement } from "react";
import { flushSync } from "react-dom";

import { copyCode, copyLabel, type CopyEnvironment, type CopyResult } from "./markdown-copy.ts";
import { codeText, type CodeLine, type MdBlock } from "./markdown-tree.ts";

export const COLLAPSE_LINES = 400;

const COPY_RESET_MS = 2_000;

function CodeLines(props: { lines: readonly CodeLine[] }): ReactElement {
  return (
    <>
      {props.lines.map((line, index) => (
        <Fragment key={index}>
          {line.map((span, offset) =>
            span.tone === null ? (
              span.text
            ) : (
              <span key={offset} className={span.tone}>
                {span.text}
              </span>
            ),
          )}
          {index < props.lines.length - 1 && "\n"}
        </Fragment>
      ))}
    </>
  );
}

function browserCopyEnvironment(select: () => boolean): CopyEnvironment {
  const clipboard: Clipboard | undefined = navigator.clipboard;

  return {
    secure: window.isSecureContext,
    writeText: clipboard ? (text) => clipboard.writeText(text) : null,
    selectText: select,
  };
}

export function CodeBlockView(props: { block: Extract<MdBlock, { kind: "code" }> }): ReactElement {
  const { language, lines } = props.block;
  const code = useRef<HTMLElement | null>(null);
  const [expanded, setExpanded] = useState(false);
  const [copied, setCopied] = useState<CopyResult | null>(null);
  const collapsed = !expanded && lines.length > COLLAPSE_LINES;

  useEffect(() => {
    if (copied === null) {
      return;
    }

    const timer = window.setTimeout(() => setCopied(null), COPY_RESET_MS);

    return () => window.clearTimeout(timer);
  }, [copied]);

  function selectAll(): boolean {
    flushSync(() => setExpanded(true));

    const selection = window.getSelection();

    if (!code.current || !selection) {
      return false;
    }

    selection.selectAllChildren(code.current);

    return true;
  }

  async function onCopy(): Promise<void> {
    setCopied(await copyCode(codeText(lines), browserCopyEnvironment(selectAll)));
  }

  return (
    <figure className="md-code">
      <figcaption className="md-code-head">
        <span className="md-code-language">{language ?? "text"}</span>
        <button type="button" className="md-code-copy" onClick={() => void onCopy()}>
          <span aria-live="polite">{copyLabel(copied)}</span>
        </button>
      </figcaption>
      <pre className="md-code-pre">
        <code ref={code}>
          <CodeLines lines={collapsed ? lines.slice(0, COLLAPSE_LINES) : lines} />
        </code>
      </pre>
      {collapsed && (
        <button type="button" className="md-code-more" onClick={() => setExpanded(true)}>
          Show all {lines.length} lines
        </button>
      )}
    </figure>
  );
}
