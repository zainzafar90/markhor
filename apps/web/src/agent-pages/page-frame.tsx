import type { ReactElement } from "react";

import { PAGE_REFERRER, PLAY_SANDBOX } from "./page-sandbox.ts";

/* key remounts: reload keeps the url */
export function PageFrame(props: { src: string; title: string; reloads: number }): ReactElement {
  return (
    <iframe
      key={`${props.src}:${props.reloads}`}
      className="page-frame"
      src={props.src}
      title={props.title}
      sandbox={PLAY_SANDBOX}
      referrerPolicy={PAGE_REFERRER}
      allow=""
    />
  );
}
