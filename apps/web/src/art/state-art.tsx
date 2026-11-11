import type { ReactElement, ReactNode } from "react";

type StateArtProps = {
  title?: string;
  className?: string;
  role?: "status" | "alert";
  children?: ReactNode;
};

export function StateArt(props: StateArtProps): ReactElement {
  return (
    <section className={`state-art ${props.className ?? ""}`} role={props.role}>
      {props.title !== undefined && <h2 className="state-art-title">{props.title}</h2>}
      {props.children}
    </section>
  );
}
