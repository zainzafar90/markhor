import type { ReactElement, ReactNode } from "react";

/* each drawing stays six lines or fewer */
export const ZEN_GARDEN = [
  "┌────────────────┐",
  "│ ~~~~~~~~~~~~~~ │",
  "│ ~~~~ ╭──╮ ~~~~ │",
  "│ ~~~~ ╰──╯ ~~~~ │",
  "│ ~~~~~~~~~~~~~~ │",
  "└────────────────┘",
].join("\n");

export const EMPTY_FRAME = [
  "┌╌╌╌╌╌╌╌╌╌╌╌┐",
  "╎           ╎",
  "╎     ·     ╎",
  "╎           ╎",
  "└╌╌╌╌╌╌╌╌╌╌╌┘",
].join("\n");

export const CRACKED_GARDEN = [
  "┌─────┬─────────┐",
  "│ ~~~ ╲ ~~~~~~~ │",
  "│ ~~~~ ╲ ~~~~~~ │",
  "│ ~~~~~ ╲ ~~~~~ │",
  "└───────┴───────┘",
].join("\n");

export const UNPLUGGED = "──═╡   ╞═──";

export type StateArtProps = {
  art: string;
  title?: string;
  className?: string;
  role?: "status" | "alert";
  children?: ReactNode;
};

/* art is decoration; the text carries the meaning */
export function StateArt(props: StateArtProps): ReactElement {
  return (
    <section className={`state-art ${props.className ?? ""}`} role={props.role}>
      <pre className="state-art-drawing" aria-hidden="true">
        {props.art}
      </pre>
      {props.title !== undefined && <h2 className="state-art-title">{props.title}</h2>}
      {props.children}
    </section>
  );
}
