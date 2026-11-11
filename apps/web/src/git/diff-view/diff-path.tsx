import type { ReactElement } from "react";

/* dir shrinks first; file name stays whole */
export function MiddlePath(props: { path: string }): ReactElement {
  const cut = props.path.lastIndexOf("/") + 1;

  return (
    <>
      <span className="diff-path-dir">{props.path.slice(0, cut)}</span>
      <span className="diff-path-base">{props.path.slice(cut)}</span>
    </>
  );
}
