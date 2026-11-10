import type { ReactElement } from "react";

import { dismissHeldPrompt, retryHeldPrompt, useHeldPrompt } from "./prompt-link-held.ts";
import "./prompt-link-notice.css";

/* shown only when a link's prompt could not be saved */
export function PromptLinkNotice(): ReactElement | null {
  if (useHeldPrompt() === null) {
    return null;
  }

  return (
    <div className="prompt-link-notice" role="alert">
      <span className="prompt-link-notice-text">
        The prompt from the link could not be saved to the chat.
      </span>
      <button type="button" className="button small" onClick={retryHeldPrompt}>
        Try again
      </button>
      <button type="button" className="button small" onClick={dismissHeldPrompt}>
        Dismiss
      </button>
    </div>
  );
}
