import {
  Fragment,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ReactElement,
} from "react";

import { MiddlePath } from "./diff-view/diff-path.tsx";
import { isTestFile } from "./diff-view/diff-test-file.ts";
import { diffTargetIndex } from "./diff-target.ts";
import { DiffViewBar, type ViewedCount } from "./diff-view/diff-view-bar.tsx";
import { diffCollapsedFlag, useDiffViewPrefs } from "./diff-view/diff-view-prefs.ts";
import { visibleFiles } from "./diff-view/diff-visible-files.ts";
import { useProgressiveCount } from "./diff-progressive.ts";

const FILES_PER_FRAME = 5;

type FileLike = { path: string; additions?: number | null; deletions?: number | null };

function FileCounts(props: { file: FileLike }): ReactElement | null {
  const { additions, deletions } = props.file;

  if (additions == null) {
    return null;
  }

  return (
    <span className="diff-counts tabular">
      <span className="diff-add">+{additions}</span>
      <span className="diff-del">−{deletions ?? 0}</span>
    </span>
  );
}

export type FileView = { open: boolean; onToggle(open: boolean): void };

/* shared by both scopes; remount to reset open */
export function DiffFileList<F extends FileLike>(props: {
  files: readonly F[];
  initialOpen(files: readonly F[]): Set<string>;
  renderFile(file: F, view: FileView): ReactElement;
  /* opened and scrolled to on mount */
  target?: string | undefined;
  viewed?: ViewedCount;
}): ReactElement {
  const prefs = useDiffViewPrefs();
  const files = useMemo(
    () => visibleFiles(props.files, prefs.hideTests ? "hide" : "show", props.target),
    [props.files, prefs.hideTests, props.target],
  );
  const { count: mounted, revealThrough } = useProgressiveCount(files.length, FILES_PER_FRAME);
  const [open, setOpen] = useState(() =>
    diffCollapsedFlag.get() ? new Set<string>() : props.initialOpen(props.files),
  );
  const rendered = useMemo(
    () => ({}),
    /* oxlint-disable-next-line react-hooks/exhaustive-deps -- new identity when mounted lines change */
    [open, files, mounted, prefs.split, prefs.ignoreSpace, prefs.wrap],
  );
  const target = useRef<string | null>(null);
  const jumped = useRef(false);

  /* runs after the commit that mounted the target */
  useLayoutEffect(() => {
    if (target.current !== null) {
      document.getElementById(`diff-${target.current}`)?.scrollIntoView();
      target.current = null;
    }
  });

  function goTo(path: string, index: number): void {
    target.current = path;
    revealThrough(index);
    toggle(path, true);
  }

  function toggle(path: string, next: boolean): void {
    setOpen((current) => {
      const copy = new Set(current);

      if (next) {
        copy.add(path);
      } else {
        copy.delete(path);
      }

      return copy;
    });
  }

  useEffect(() => {
    const index = diffTargetIndex(files, props.target);

    if (!jumped.current && index >= 0) {
      jumped.current = true;
      target.current = files[index]?.path ?? null;
      revealThrough(index);
      setOpen((current) => new Set(current).add(files[index]?.path ?? ""));
    }
  }, [files, props.target, revealThrough]);

  return (
    <>
      <DiffViewBar
        rendered={rendered}
        hasTests={props.files.some((file) => isTestFile(file.path))}
      />
      <div className="diff-files-head">
        <span>Files</span>
        {props.viewed && (
          <span className="tabular" aria-live="polite">
            Viewed {props.viewed.viewed}/{props.viewed.total}
          </span>
        )}
      </div>
      <nav className="diff-files" aria-label="Changed files">
        {files.map((file, index) => (
          <a
            key={file.path}
            href={`#diff-${file.path}`}
            className="diff-files-link"
            onClick={(event) => {
              event.preventDefault();
              goTo(file.path, index);
            }}
          >
            <MiddlePath path={file.path} />
            <FileCounts file={file} />
          </a>
        ))}
      </nav>
      {files.slice(0, mounted).map((file) => (
        <Fragment key={file.path}>
          {props.renderFile(file, {
            open: open.has(file.path),
            onToggle: (next) => toggle(file.path, next),
          })}
        </Fragment>
      ))}
    </>
  );
}
