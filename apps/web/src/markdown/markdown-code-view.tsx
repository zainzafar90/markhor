import { Fragment, use, useRef, useState, type ReactElement } from "react";
import { flushSync } from "react-dom";

import "../styles/code-run.css";
import { FilePathLink } from "../file-links/linked-text.tsx";
import { CheckIcon, CopyIcon } from "./code-icons.tsx";
import { CodeRunButton } from "./code-run-button.tsx";
import { CodeRunContext, isShellLanguage, lineCountLabel } from "./code-run.ts";
import { copyCode, copyLabel, type CopyEnvironment, type CopyResult } from "./markdown-copy.ts";
import { codeText, type CodeLine, type MdBlock } from "./markdown-tree.ts";
import { codeWrapFlag, useFlag } from "./rich-flag-store.ts";
import { FLASH_MS, useFlash } from "./use-flash.ts";

export const COLLAPSE_LINES = 400;

/* hints that need reading stay longer */
const COPY_HINT_MS = 4_000;

export function CodeLines(props: { lines: readonly CodeLine[] }): ReactElement {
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
  const { language, lines, title } = props.block;
  const wrap = useFlag(codeWrapFlag);
  const code = useRef<HTMLElement | null>(null);
  const [expanded, setExpanded] = useState(false);
  const [copied, flashCopied] = useFlash<CopyResult>();
  const run = use(CodeRunContext);
  const collapsed = !expanded && lines.length > COLLAPSE_LINES;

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
    const result = await copyCode(codeText(lines), browserCopyEnvironment(selectAll));

    flashCopied(result, result.kind === "copied" ? FLASH_MS : COPY_HINT_MS);
  }

  return (
    <figure className="md-code">
      <figcaption className="md-code-head">
        <span className="md-code-language">{language ?? "text"}</span>
        {title && (
          <span className="md-code-title">
            <FilePathLink href={title}>{title}</FilePathLink>
          </span>
        )}
        <span className="md-code-lines">{lineCountLabel(lines.length)}</span>
        {run && isShellLanguage(language) && <CodeRunButton code={codeText(lines)} run={run} />}
        <button
          type="button"
          className="md-code-action"
          aria-pressed={wrap}
          onClick={() => codeWrapFlag.set(!wrap)}
        >
          Wrap
        </button>
        <button type="button" className="md-code-action" onClick={() => void onCopy()}>
          {copied?.kind === "copied" ? <CheckIcon /> : <CopyIcon />}
          <span aria-live="polite">{copyLabel(copied)}</span>
        </button>
      </figcaption>
      <pre className={wrap ? "md-code-pre md-code-wrap" : "md-code-pre"}>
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
