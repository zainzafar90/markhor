import type { ReactElement } from "react";

/* head cuts first; parent and name stay */
export function MiddlePath(props: { path: string }): ReactElement {
  const cut = props.path.lastIndexOf("/") + 1;
  const parentAt = props.path.lastIndexOf("/", cut - 2) + 1;

  return (
    <>
      <span className="diff-path-dir">
        <bdi dir="ltr">{props.path.slice(0, parentAt)}</bdi>
      </span>
      <span className="diff-path-parent">{props.path.slice(parentAt, cut)}</span>
      <span className="diff-path-base">{props.path.slice(cut)}</span>
    </>
  );
}
