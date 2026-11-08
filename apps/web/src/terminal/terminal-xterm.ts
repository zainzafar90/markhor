import { Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";

import type { Match } from "./terminal-find.ts";
import type { TerminalLink } from "./terminal-links.ts";
import { fitSize } from "./terminal-size.ts";
import { readXtermTheme } from "./terminal-theme.ts";

const SCROLLBACK = 5_000;
const DROPPED_LINE = "\x1b[2m-- earlier output dropped --\x1b[0m\r\n";

type ScreenOptions = {
  fontSize: number;
  fontFamily: string;
  links(line: string): TerminalLink[];
  onLink(link: TerminalLink): void;
  onFindKey(): void;
};

export type TerminalScreen = {
  write(bytes: Uint8Array): void;
  reset(bytes: Uint8Array, dropped: boolean): void;
  onData(handler: (text: string) => void): void;
  setFont(size: number): void;
  setFontFamily(family: string): void;
  /* null until a cell is measured */
  fit(): { cols: number; rows: number } | null;
  focus(): void;
  setKeyboard(on: boolean): void;
  bracketedPaste(): boolean;
  appCursor(): boolean;
  selection(): string;
  /* buffer lines, 1-based; null: nothing selected */
  selectionRows(): { from: number; to: number } | null;
  onSelection(handler: () => void): void;
  clearSelection(): void;
  bufferLines(): string[];
  select(match: Match): void;
  dispose(): void;
};

function cellOf(host: HTMLElement, term: Terminal): { width: number; height: number } {
  const screen = host.querySelector<HTMLElement>(".xterm-screen");

  return {
    width: (screen?.offsetWidth ?? 0) / term.cols,
    height: (screen?.offsetHeight ?? 0) / term.rows,
  };
}

function quiet(textarea: HTMLTextAreaElement | undefined): void {
  textarea?.setAttribute("autocorrect", "off");
  textarea?.setAttribute("autocapitalize", "off");
  textarea?.setAttribute("autocomplete", "off");
  textarea?.setAttribute("spellcheck", "false");
}

function registerLinks(term: Terminal, options: ScreenOptions): void {
  term.registerLinkProvider({
    provideLinks(row, callback) {
      const line = term.buffer.active.getLine(row - 1)?.translateToString(true) ?? "";
      const found = options.links(line);

      callback(
        found.length === 0
          ? undefined
          : found.map((link) => ({
              text: link.text,
              range: { start: { x: link.start + 1, y: row }, end: { x: link.end, y: row } },
              activate: () => options.onLink(link),
            })),
      );
    },
  });
}

export function createScreen(host: HTMLElement, options: ScreenOptions): TerminalScreen {
  const term = new Terminal({
    fontSize: options.fontSize,
    fontFamily: options.fontFamily,
    theme: readXtermTheme(host),
    scrollback: SCROLLBACK,
    macOptionIsMeta: true,
    cursorBlink: false,
  });

  term.open(host);
  quiet(term.textarea);
  registerLinks(term, options);
  term.attachCustomKeyEventHandler((event) => {
    const find =
      (event.metaKey || (event.ctrlKey && event.shiftKey)) && event.key.toLowerCase() === "f";

    if (find && event.type === "keydown") {
      options.onFindKey();
    }

    return !find;
  });

  return {
    write: (bytes) => term.write(bytes),
    reset(bytes, dropped) {
      term.reset();

      if (dropped) {
        term.write(DROPPED_LINE);
      }

      term.write(bytes);
    },
    onData(handler) {
      term.onData(handler);
    },
    setFont(size) {
      term.options.fontSize = size;
    },
    setFontFamily(family) {
      term.options.fontFamily = family;
    },
    fit() {
      const cell = cellOf(host, term);
      const size = fitSize({
        width: host.clientWidth,
        height: host.clientHeight,
        cellWidth: cell.width,
        cellHeight: cell.height,
      });

      if (size !== null && (size.cols !== term.cols || size.rows !== term.rows)) {
        term.resize(size.cols, size.rows);
      }

      return size;
    },
    focus: () => term.focus(),
    setKeyboard(on) {
      if (term.textarea) {
        term.textarea.inputMode = on ? "text" : "none";
      }
    },
    bracketedPaste: () => term.modes.bracketedPasteMode,
    appCursor: () => term.modes.applicationCursorKeysMode,
    selection: () => term.getSelection(),
    selectionRows() {
      const range = term.getSelectionPosition();

      return range === undefined ? null : { from: range.start.y + 1, to: range.end.y + 1 };
    },
    onSelection(handler) {
      term.onSelectionChange(handler);
    },
    clearSelection: () => term.clearSelection(),
    bufferLines() {
      const buffer = term.buffer.active;

      return Array.from(
        { length: buffer.length },
        (_, row) => buffer.getLine(row)?.translateToString(true) ?? "",
      );
    },
    select(match) {
      term.select(match.col, match.row, match.length);
      term.scrollToLine(Math.max(0, match.row - Math.floor(term.rows / 2)));
    },
    dispose: () => term.dispose(),
  };
}
