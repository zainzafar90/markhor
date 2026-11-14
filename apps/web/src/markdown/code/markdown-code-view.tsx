import { Fragment, use, useRef, useState, type ReactElement } from "react";
import { flushSync } from "react-dom";

import "../../styles/code-run.css";
import "./rich-code-lines.css";
import { FilePathLink } from "../../file-links/linked-text.tsx";
import { browserCopyEnvironment } from "../../ui/browser-copy.ts";
import { CheckIcon, CopyIcon, ExpandIcon, LinesIcon, WrapIcon } from "./code-icons.tsx";
import { CodeExpandDialog } from "./code-expand-dialog.tsx";
import { CodeRunButton } from "./code-run-button.tsx";
import { CodeTerminalButton } from "./code-terminal-button.tsx";
import { OpenInTerminalContext } from "../../terminal/terminal-handoff.ts";
import { CodeRunContext, isShellLanguage, lineCountLabel } from "./code-run.ts";
import { copyCode, copyLabel, type CopyResult } from "../blocks/markdown-copy.ts";
import { codeText, type CodeLine, type MdBlock } from "../parse/markdown-tree.ts";
import { codeWrapFlag, useFlag } from "../rich/rich-flag-store.ts";
import { createCodeWrapStore } from "./rich-code-wrap.ts";
import { FLASH_MS, useFlash } from "../blocks/use-flash.ts";

const COLLAPSE_LINES = 400;

/* hints that need reading stay longer */
const COPY_HINT_MS = 4_000;

export function CodeLines(props: { lines: readonly CodeLine[]; numbered?: boolean }): ReactElement {
  return (
    <>
      {props.lines.map((line, index) => (
        <Fragment key={index}>
          {props.numbered && (
            <span className="md-code-line-number" aria-hidden="true" data-find-skip>
              {index + 1}
            </span>
          )}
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

export function CodeBlockView(props: { block: Extract<MdBlock, { kind: "code" }> }): ReactElement {
  const { language, lines, title } = props.block;
  const [wrapStore] = useState(() => createCodeWrapStore(codeWrapFlag));
  const wrap = useFlag(wrapStore);
  const code = useRef<HTMLElement | null>(null);
  const [expanded, setExpanded] = useState(false);
  const [open, setOpen] = useState(false);
  const [numbered, setNumbered] = useState(false);
  const [copied, flashCopied] = useFlash<CopyResult>();
  const run = use(CodeRunContext);
  const openInTerminal = use(OpenInTerminalContext);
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
        {language !== null && <span className="md-code-language">{language.toLowerCase()}</span>}
        {title && (
          <span className="md-code-title">
            <FilePathLink href={title}>{title}</FilePathLink>
          </span>
        )}
        <span className="md-code-lines">{lineCountLabel(lines.length)}</span>
        {run && isShellLanguage(language) && <CodeRunButton code={codeText(lines)} run={run} />}
        {openInTerminal && isShellLanguage(language) && (
          <CodeTerminalButton code={codeText(lines)} open={openInTerminal} />
        )}
        <button
          type="button"
          className="md-code-action md-code-toggle"
          aria-label="Line numbers"
          aria-pressed={numbered}
          onClick={() => setNumbered(!numbered)}
        >
          <LinesIcon />
          <span className="md-code-action-label">Line numbers</span>
        </button>
        <button
          type="button"
          className="md-code-action md-code-toggle"
          aria-label="Wrap"
          aria-pressed={wrap}
          onClick={() => wrapStore.set(!wrap)}
        >
          <WrapIcon />
          <span className="md-code-action-label">Wrap</span>
        </button>
        <span className="md-code-hint" aria-live="polite">
          {copied === null ? "" : copyLabel(copied)}
        </span>
        <button
          type="button"
          className="md-code-action md-code-icon"
          aria-label="Copy code"
          onClick={() => void onCopy()}
        >
          {copied?.kind === "copied" ? <CheckIcon /> : <CopyIcon />}
        </button>
        <button
          type="button"
          className="md-code-action md-code-icon"
          aria-label="Expand code"
          onClick={() => setOpen(true)}
        >
          <ExpandIcon />
        </button>
      </figcaption>
      <pre className={wrap ? "md-code-pre md-code-wrap" : "md-code-pre"}>
        <code ref={code}>
          <CodeLines
            lines={collapsed ? lines.slice(0, COLLAPSE_LINES) : lines}
            numbered={numbered}
          />
        </code>
      </pre>
      {collapsed && (
        <button type="button" className="md-code-more" onClick={() => setExpanded(true)}>
          Show all {lines.length} lines
        </button>
      )}
      {open && (
        <CodeExpandDialog
          title={language?.toLowerCase() ?? "Code"}
          lines={lines}
          onClose={() => setOpen(false)}
        />
      )}
    </figure>
  );
}
