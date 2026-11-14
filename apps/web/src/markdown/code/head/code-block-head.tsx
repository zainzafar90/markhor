import { use, useRef, useState, type ReactElement } from "react";

import { DotsIcon } from "../../../art/icon.tsx";
import { FilePathLink } from "../../../file-links/linked-text.tsx";
import { usePanelWidth } from "../../../shell/use-shell-width.ts";
import { OpenInTerminalContext } from "../../../terminal/terminal-handoff.ts";
import { Menu } from "../../../ui/menu.tsx";
import { copyLabel, type CopyResult } from "../../blocks/markdown-copy.ts";
import { CheckIcon, CopyIcon, ExpandIcon, LinesIcon, WrapIcon } from "../code-icons.tsx";
import { codeHeadItems } from "./code-head-items.ts";
import { CodeRunButton, useCodeRun } from "../code-run-button.tsx";
import { CodeRunContext, isShellLanguage, lineCountLabel } from "../code-run.ts";
import { CodeTerminalButton } from "../code-terminal-button.tsx";

type Props = {
  language: string | null;
  title: string | null | undefined;
  lineCount: number;
  code: string;
  numbered: boolean;
  wrap: boolean;
  copied: CopyResult | null;
  onNumbered(): void;
  onWrap(): void;
  onCopy(): void;
  onExpand(): void;
};

function Toggle(props: {
  label: string;
  on: boolean;
  onClick(): void;
  children: ReactElement;
}): ReactElement {
  return (
    <button
      type="button"
      className="md-code-action md-code-toggle"
      aria-label={props.label}
      aria-pressed={props.on}
      onClick={props.onClick}
    >
      {props.children}
      <span className="md-code-action-label">{props.label}</span>
    </button>
  );
}

/* phone: extras sit in a menu */
export function CodeBlockHead(props: Props): ReactElement {
  const shell = isShellLanguage(props.language);
  const run = use(CodeRunContext);
  const openInTerminal = use(OpenInTerminalContext);
  const runner = useCodeRun(props.code, shell ? run : null);
  const phone = usePanelWidth() === "phone";
  const [menuOpen, setMenuOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const terminal = shell && openInTerminal ? () => openInTerminal(props.code) : null;

  return (
    <figcaption className="md-code-head">
      {props.language !== null && (
        <span className="md-code-language">{props.language.toLowerCase()}</span>
      )}
      {props.title && (
        <span className="md-code-title">
          <FilePathLink href={props.title}>{props.title}</FilePathLink>
        </span>
      )}
      <span className="md-code-lines">{lineCountLabel(props.lineCount)}</span>
      {!phone && run && shell && <CodeRunButton runner={runner} />}
      {!phone && terminal && openInTerminal && (
        <CodeTerminalButton code={props.code} open={openInTerminal} />
      )}
      {!phone && (
        <>
          <Toggle label="Line numbers" on={props.numbered} onClick={props.onNumbered}>
            <LinesIcon />
          </Toggle>
          <Toggle label="Wrap" on={props.wrap} onClick={props.onWrap}>
            <WrapIcon />
          </Toggle>
        </>
      )}
      <span className="md-code-hint" aria-live="polite">
        {props.copied === null ? "" : copyLabel(props.copied)}
      </span>
      {phone && (
        <button
          ref={trigger}
          type="button"
          className="md-code-action md-code-icon"
          aria-label="More code actions"
          aria-haspopup="menu"
          aria-expanded={menuOpen}
          onClick={() => setMenuOpen(true)}
        >
          <DotsIcon size={16} />
        </button>
      )}
      {menuOpen && phone && (
        <Menu
          label="More code actions"
          items={codeHeadItems({
            run: run && shell ? runner.run : null,
            terminal,
            numbered: props.numbered,
            wrap: props.wrap,
            toggleNumbered: props.onNumbered,
            toggleWrap: props.onWrap,
          })}
          anchor={trigger}
          onClose={() => setMenuOpen(false)}
        />
      )}
      <button
        type="button"
        className="md-code-action md-code-icon"
        aria-label="Copy code"
        onClick={props.onCopy}
      >
        {props.copied?.kind === "copied" ? <CheckIcon /> : <CopyIcon />}
      </button>
      <button
        type="button"
        className="md-code-action md-code-icon"
        aria-label="Expand code"
        onClick={props.onExpand}
      >
        <ExpandIcon />
      </button>
      {runner.sheet}
    </figcaption>
  );
}
