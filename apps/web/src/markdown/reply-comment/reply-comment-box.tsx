import { useEffect, useRef, type KeyboardEvent, type ReactElement, type RefObject } from "react";

import { commentKeyAction } from "./reply-comment-keys.ts";
import "../../styles/reply-comment-popover.css";

/* keyboard height, so a bottom sheet clears it */
function useKeyboardInset(target: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const viewport = window.visualViewport;

    if (!viewport) {
      return;
    }

    const place = (): void => {
      const inset = window.innerHeight - viewport.height - viewport.offsetTop;

      target.current?.style.setProperty("--keyboard", `${Math.max(0, inset)}px`);
    };

    place();
    viewport.addEventListener("resize", place);
    viewport.addEventListener("scroll", place);

    return () => {
      viewport.removeEventListener("resize", place);
      viewport.removeEventListener("scroll", place);
    };
  }, [target]);
}

export function ReplyCommentBox(props: {
  quote: string;
  error: string | null;
  draft?: string;
  onDraft?(text: string): void;
  onSave(text: string, send: boolean): void;
  onCancel(): void;
}): ReactElement {
  const root = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLTextAreaElement>(null);

  useKeyboardInset(root);

  useEffect(() => {
    input.current?.focus({ preventScroll: true });
  }, []);

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void {
    const action = commentKeyAction({
      key: event.key,
      shift: event.shiftKey,
      ctrl: event.ctrlKey,
      meta: event.metaKey,
      alt: event.altKey,
      composing: event.nativeEvent.isComposing || event.keyCode === 229,
    });

    if (action === null) {
      return;
    }

    event.preventDefault();

    if (action === "cancel") {
      props.onCancel();
      return;
    }

    props.onSave(event.currentTarget.value, action === "save-send");
  }

  return (
    <div ref={root} className="reply-box" role="dialog" aria-label="Comment on selection">
      <blockquote className="reply-box-quote">{props.quote}</blockquote>
      <textarea
        ref={input}
        className="reply-box-input"
        rows={2}
        placeholder="Comment (optional)"
        aria-label="Comment"
        enterKeyHint="done"
        defaultValue={props.draft ?? ""}
        onChange={(event) => props.onDraft?.(event.currentTarget.value)}
        onKeyDown={onKeyDown}
      />
      {props.error !== null && (
        <p role="alert" className="message-error">
          {props.error}
        </p>
      )}
      <div className="reply-box-actions">
        <button type="button" className="button" onClick={props.onCancel}>
          Cancel
        </button>
        <button
          type="button"
          className="button"
          onClick={() => props.onSave(input.current?.value ?? "", true)}
        >
          Save and send
        </button>
        <button
          type="button"
          className="button primary"
          onClick={() => props.onSave(input.current?.value ?? "", false)}
        >
          Save
        </button>
      </div>
    </div>
  );
}
