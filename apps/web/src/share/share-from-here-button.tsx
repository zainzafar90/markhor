import type { ReactElement } from "react";

import { ShareIcon } from "../art/icon.tsx";
import { useShareStart } from "./share-open.ts";

export function ShareFromHereButton(props: { ordinal: number }): ReactElement | null {
  const start = useShareStart();

  if (start === null) {
    return null;
  }

  return (
    <button
      type="button"
      className="message-row-button"
      aria-label="Share from here"
      title="Share from here"
      onClick={() => start(props.ordinal)}
    >
      <ShareIcon size={14} />
    </button>
  );
}
