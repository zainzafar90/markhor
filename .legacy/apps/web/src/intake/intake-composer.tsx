import { useEffect, useId, useRef, useState, type FormEvent, type KeyboardEvent } from "react";
import { loadDraft, saveDraft } from "./drafts";
import { browserStorage } from "./use-intake";

/** Draft is tab-local and only leaves through an explicit "Queue message". */
export function IntakeComposer({
  targetKey,
  seed,
  sendBlocked,
  onSeedConsumed,
  onQueue,
}: {
  targetKey: string;
  /** Text copied from an unaccepted message. It becomes a new, unsent draft. */
  seed: string | null;
  /** Why sending is unavailable right now; drafting always works. */
  sendBlocked: string | null;
  onSeedConsumed: () => void;
  /** Resolves true once the intention is durably recorded. */
  onQueue: (text: string) => Promise<boolean>;
}) {
  const [saving, setSaving] = useState(false);
  const drafts = browserStorage("sessionStorage");
  const [text, setText] = useState(() => {
    const existing = loadDraft(drafts, targetKey);
    if (!seed) return existing;
    const merged = existing.trim() ? `${existing}\n\n${seed}` : seed;
    saveDraft(drafts, targetKey, merged);
    return merged;
  });
  const textRef = useRef(text);
  textRef.current = text;
  const id = useId();
  useEffect(() => {
    if (seed) onSeedConsumed();
    // Once per mount: the seed was already merged into the draft above.
  }, []);

  function update(next: string) {
    setText(next);
    saveDraft(drafts, targetKey, next);
  }

  async function submit(event?: FormEvent) {
    event?.preventDefault();
    if (!text.trim() || saving || sendBlocked) return;
    const submitted = text;
    setSaving(true);
    const recorded = await onQueue(submitted);
    setSaving(false);
    // Clear only once durably recorded, and only if nothing was typed since.
    if (recorded && textRef.current === submitted) update("");
  }

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) void submit();
  }

  return (
    <form className="composer intake-composer" onSubmit={(event) => void submit(event)}>
      <label htmlFor={id} className="visually-hidden">
        Message to queue
      </label>
      <textarea
        id={id}
        value={text}
        placeholder="Queue a message for this conversation…"
        onChange={(e) => update(e.target.value)}
        onKeyDown={onKeyDown}
      />
      <div>
        <span aria-live="polite">
          {saving
            ? "Saving a durable copy…"
            : text.trim()
              ? `Draft · not submitted${sendBlocked ? ` · ${sendBlocked}` : ""}`
              : (sendBlocked ?? "Queued messages wait for a runner")}
        </span>
        <button
          type="submit"
          className="intake-primary"
          disabled={!text.trim() || saving || sendBlocked !== null}
        >
          Queue message
        </button>
      </div>
    </form>
  );
}
