import { Fragment, useMemo, type ReactElement, type ReactNode } from "react";

import type { FileRef } from "../../file-links/file-link-scan.ts";
import { AddButton, KindNote, LineNumber, ToneText } from "./diff-line-cells.tsx";
import { useLineComment } from "../diff-line-comment.tsx";
import { patchLines, type PatchLine } from "../diff-patch.ts";
import { survivingLine } from "./diff-old/diff-old-line.ts";
import { findAttrs } from "./find/diff-find-match.ts";
import { splitRows } from "./diff-split.ts";
import { useDiffViewPrefs } from "./diff-view-prefs.ts";
import { carriedBy, ignoreWhitespace } from "./diff-whitespace.ts";
import { useDiffSyntax } from "../diff-syntax/use-diff-syntax.ts";
import type { CodeLine } from "../../markdown/parse/markdown-tree.ts";

const NO_HIDDEN: ReadonlySet<number> = new Set();
const NO_CARRIED: ReadonlyMap<number, readonly number[]> = new Map();

type Comment = ReturnType<typeof useLineComment>;

type Shared = {
  lines: readonly PatchLine[];
  tones: CodeLine[] | null;
  comment: Comment;
  file: FileRef | null;
  annotate?: ((index: number) => ReactNode) | undefined;
  carried: ReadonlyMap<number, readonly number[]>;
};

function classes(shared: Shared, index: number, base: string): string {
  const { comment } = shared;

  return `${base} diff-line-${shared.lines[index]?.kind}${comment.covers(index) ? " diff-line-picked" : ""}${comment.marked?.(index) ? " diff-line-pending" : ""}`;
}

function UnifiedRow(props: { shared: Shared; index: number }): ReactElement | null {
  const { shared, index } = props;
  const line = shared.lines[index];

  if (!line) {
    return null;
  }

  return (
    <div
      className={classes(shared, index, "diff-line")}
      role="row"
      {...shared.comment.rowProps?.(index)}
    >
      {shared.comment.enabled && (
        <AddButton line={line} onPick={() => shared.comment.pick(index)} />
      )}
      <LineNumber
        value={line.oldNo}
        file={shared.file}
        target={survivingLine(shared.lines, index)}
      />
      <LineNumber value={line.newNo} file={shared.file} />
      <span
        className="diff-text"
        role="cell"
        {...findAttrs(line, index, line.kind === "del" ? "old" : "new")}
      >
        <KindNote kind={line.kind} />
        <ToneText line={line} tones={shared.tones?.[index]} />
      </span>
    </div>
  );
}

function Half(props: { shared: Shared; index: number | null; side: "old" | "new" }): ReactElement {
  const { shared, index } = props;
  const line = index === null ? undefined : shared.lines[index];

  if (index === null || !line) {
    return <div className="diff-half diff-half-empty" role="cell" />;
  }

  return (
    <div
      className={classes(shared, index, "diff-half")}
      role="cell"
      {...shared.comment.rowProps?.(index)}
    >
      {shared.comment.enabled && (
        <AddButton line={line} onPick={() => shared.comment.pick(index)} />
      )}
      <LineNumber
        value={props.side === "old" ? line.oldNo : line.newNo}
        file={shared.file}
        target={props.side === "old" ? survivingLine(shared.lines, index) : undefined}
      />
      <span className="diff-text" {...findAttrs(line, index, props.side)}>
        <KindNote kind={line.kind} />
        <ToneText line={line} tones={shared.tones?.[index]} />
      </span>
    </div>
  );
}

function Extras(props: { shared: Shared; indexes: readonly (number | null)[] }): ReactElement {
  const { shared } = props;
  const indexes = props.indexes.flatMap((index) =>
    index === null ? [null] : [index, ...(shared.carried.get(index) ?? [])],
  );

  return (
    <>
      {indexes.map((index) =>
        index === null ? null : (
          <Fragment key={index}>
            {shared.comment.box(index)}
            {shared.annotate?.(index)}
          </Fragment>
        ),
      )}
    </>
  );
}

/* text nodes only; patches never parsed as HTML */
export function PatchView(props: {
  text: string;
  file: FileRef | null;
  path: string;
  annotate?: (index: number) => ReactNode;
}): ReactElement {
  const prefs = useDiffViewPrefs();
  const base = useMemo(() => patchLines(props.text), [props.text]);
  const view = useMemo(
    () => (prefs.ignoreSpace ? ignoreWhitespace(base) : { lines: base, hidden: NO_HIDDEN }),
    [prefs.ignoreSpace, base],
  );
  const carried = useMemo(
    () => (prefs.ignoreSpace ? carriedBy(base, view.hidden) : NO_CARRIED),
    [prefs.ignoreSpace, base, view],
  );
  const comment = useLineComment(props.path, view.lines);
  const tones = useDiffSyntax(props.path, base);
  const shared: Shared = {
    lines: view.lines,
    tones,
    comment,
    file: props.file,
    annotate: props.annotate,
    carried,
  };
  const rows = useMemo(
    () => (prefs.split ? splitRows(view.lines, view.hidden) : null),
    [prefs.split, view],
  );
  const mode = `${prefs.split ? " diff-patch-split" : ""}${prefs.wrap ? " diff-patch-wrap" : ""}${prefs.altColors ? " diff-patch-alt" : ""}`;

  return (
    <div className={`diff-patch${mode}`} role="table" aria-label="Patch">
      {rows
        ? rows.map((row) =>
            row.kind === "full" ? (
              <Fragment key={row.index}>
                <UnifiedRow shared={shared} index={row.index} />
                <Extras shared={shared} indexes={[row.index]} />
              </Fragment>
            ) : (
              <Fragment key={`${row.left}:${row.right}`}>
                <div className="diff-split-row" role="row">
                  <Half shared={shared} index={row.left} side="old" />
                  <Half shared={shared} index={row.right} side="new" />
                </div>
                <Extras
                  shared={shared}
                  indexes={row.left === row.right ? [row.left] : [row.left, row.right]}
                />
              </Fragment>
            ),
          )
        : view.lines.map((_, index) =>
            view.hidden.has(index) ? null : (
              <Fragment key={index}>
                <UnifiedRow shared={shared} index={index} />
                <Extras shared={shared} indexes={[index]} />
              </Fragment>
            ),
          )}
    </div>
  );
}
