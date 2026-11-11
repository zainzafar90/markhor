import { useEffect, useState, type FormEvent, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useDrawerScope } from "../shell/use-shell-width.ts";
import { findAction } from "../shortcuts/shortcut-match.ts";
import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { sendChatMessage } from "./composer-send.ts";
import { QuickChipIcon } from "./quick/quick-chip-icon.tsx";
import { QuickEditMenu } from "./quick/quick-edit-menu.tsx";
import { MAX_REPLY, rankReplies } from "./quick/quick-rank.ts";
import { addReply, recordSent, useQuickState } from "./quick/quick-store.ts";
import type { ComposerText } from "./use-composer-text.ts";
import "../styles/desktop-composer.css";

const DIGITS = ["Digit1", "Digit2", "Digit3", "Digit4"];

/* plain Alt+digit, never a bound shortcut */
function chipIndex(event: KeyboardEvent, taken: boolean): number {
  const plain = event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey;

  return plain && !taken ? DIGITS.indexOf(event.code) : -1;
}

function AddReply(props: { onDone(): void }): ReactElement {
  function save(event: FormEvent<HTMLFormElement>): void {
    event.preventDefault();
    addReply(String(new FormData(event.currentTarget).get("reply") ?? ""));
    props.onDone();
  }

  return (
    <form className="quick-add" onSubmit={save}>
      <input
        name="reply"
        className="quick-add-input"
        aria-label="Add reply"
        placeholder="Add reply"
        maxLength={MAX_REPLY}
        autoComplete="off"
        /* opened by a click on the menu row */
        autoFocus
        onBlur={props.onDone}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.stopPropagation();
            props.onDone();
          }
        }}
      />
    </form>
  );
}

export function ComposerQuick(props: {
  store: TranscriptStore;
  draft: ComposerText;
  model: string | null;
  /* blocked while handoff or chat-group holds the send */
  blocked: boolean;
  offered: boolean;
}): ReactElement | null {
  const session = useAppSession();
  const [error, setError] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);
  const desktop = useDrawerScope() === null;
  const { bindings } = useShortcutBindings();
  const quick = useQuickState();
  const { draft, offered, blocked, store, model } = props;
  const replies = rankReplies(quick);

  function say(text: string): void {
    const result = sendChatMessage(session, store, text, model);

    setError(result.kind === "failed" ? result.message : null);

    if (result.kind === "sent") {
      recordSent(text);
    }
  }

  useEffect(() => {
    if (!desktop || !offered || blocked) {
      return;
    }

    const onKey = (event: KeyboardEvent): void => {
      const taken = findAction(event, bindings) !== null;
      const reply = replies[chipIndex(event, taken)];

      if (reply !== undefined && event.target === draft.input.current && !event.isComposing) {
        event.preventDefault();
        say(reply);
      }
    };

    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  if (!desktop) {
    return null;
  }

  return (
    <div className="composer-quick">
      {offered && (
        <>
          {replies.map((text, index) => (
            <button
              key={text}
              type="button"
              className="quick-chip"
              disabled={blocked}
              aria-keyshortcuts={`Alt+${index + 1}`}
              onClick={() => say(text)}
            >
              <QuickChipIcon text={text} />
              {text}
              <kbd className="quick-key" aria-hidden="true">
                ⌥{index + 1}
              </kbd>
            </button>
          ))}
          {adding && <AddReply onDone={() => setAdding(false)} />}
          <span className="quick-gap" />
          <QuickEditMenu replies={replies} pinned={quick.pinned} onAdd={() => setAdding(true)} />
        </>
      )}
      {error !== null && (
        <span role="alert" className="message-error">
          {error}
        </span>
      )}
    </div>
  );
}
