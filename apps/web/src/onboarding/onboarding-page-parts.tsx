import type { ReactElement, ReactNode } from "react";

import { HornMark } from "./art/horn-mark.tsx";

/* the title takes focus on each step */
export function PageHead(props: { title: string; line: ReactNode }): ReactElement {
  return (
    <header className="setup-head">
      <h1 id="onboarding-title" className="setup-title" tabIndex={-1}>
        {props.title}
      </h1>
      <p className="setup-line">{props.line}</p>
    </header>
  );
}

export function CentredPage(props: {
  title: string;
  line: string;
  drawMark?: boolean;
  children: ReactNode;
}): ReactElement {
  return (
    <div className="setup-centred">
      <HornMark draw={props.drawMark} />
      <PageHead title={props.title} line={props.line} />
      {props.children}
    </div>
  );
}

export function WideButton(props: { label: string; onClick(): void }): ReactElement {
  return (
    <button type="button" className="button primary setup-start" onClick={props.onClick}>
      {props.label}
    </button>
  );
}
