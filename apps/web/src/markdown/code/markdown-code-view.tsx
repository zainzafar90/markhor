import { Fragment, useRef, useState, type ReactElement } from "react";
import { flushSync } from "react-dom";

import "../../styles/code-run.css";
import "./rich-code-lines.css";
import { browserCopyEnvironment } from "../../ui/browser-copy.ts";
import { CodeBlockHead } from "./head/code-block-head.tsx";
import { CodeExpandDialog } from "./code-expand-dialog.tsx";
import { copyCode, type CopyResult } from "../blocks/markdown-copy.ts";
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
      <CodeBlockHead
        language={language}
        title={title}
        lineCount={lines.length}
        code={codeText(lines)}
        numbered={numbered}
        wrap={wrap}
        copied={copied}
        onNumbered={() => setNumbered(!numbered)}
        onWrap={() => wrapStore.set(!wrap)}
        onCopy={() => void onCopy()}
        onExpand={() => setOpen(true)}
      />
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
