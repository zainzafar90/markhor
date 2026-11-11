import type { ReactElement } from "react";

/* dir shrinks first; rtl cuts its head, no gap */
export function MiddlePath(props: { path: string }): ReactElement {
  const cut = props.path.lastIndexOf("/") + 1;

  return (
    <>
      <span className="diff-path-dir">
        <bdi dir="ltr">{props.path.slice(0, cut)}</bdi>
      </span>
      <span className="diff-path-base">{props.path.slice(cut)}</span>
    </>
  );
}
