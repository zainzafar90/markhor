import { useEffect, useRef, useState } from "react";

import { draftOffer, keepDraft, type DraftOffer, type DraftPort } from "./file-editor-draft.ts";
import { openDraftPort } from "./file-editor-draft-idb.ts";
import type { EditorState } from "./file-editor-model.ts";
import { useLatest } from "../ui/use-latest.ts";

/* typing settles this long before writing */
const KEEP_DELAY_MS = 400;

let opening: Promise<DraftPort | null> | null = null;

function sharedPort(): Promise<DraftPort | null> {
  opening ??= openDraftPort();

  return opening;
}

function report(action: string, error: unknown): void {
  console.warn(`markhor: unsaved-text copy not ${action}`, error);
}

function writeCopy(
  port: DraftPort,
  key: string,
  held: EditorState,
  wrote: { current: boolean },
): void {
  const draft = { text: held.draft, baseHash: held.base.hash, savedAt: Date.now() };
  const mayRemove = wrote.current;

  wrote.current ||= draft.text !== held.base.text;
  keepDraft(port, key, draft, held.base, mayRemove).catch((error: unknown) =>
    report("written", error),
  );
}

export type FileDraft = {
  offer: DraftOffer | null;
  dismiss(): void;
  discard(): void;
  /* the restored text replaces the stored copy when next written */
  release(): void;
};

export function useFileDraft(key: string, state: EditorState): FileDraft {
  const [port, setPort] = useState<DraftPort | null>(null);
  const [offer, setOffer] = useState<DraftOffer | null>(null);
  const [checked, setChecked] = useState(false);
  const [openedWith] = useState(state.base);
  const latest = useLatest(state);
  const asking = useLatest(offer);
  const discarded = useRef(false);
  const wrote = useRef(false);

  useEffect(() => {
    let live = true;

    void sharedPort().then(async (opened) => {
      if (!live || opened === null) {
        return;
      }

      setPort(opened);

      try {
        const stored = await opened.read(key);

        if (live) {
          setOffer(draftOffer(stored, openedWith));
        }
      } catch (error) {
        report("read", error);
      } finally {
        setChecked(live);
      }
    });

    return () => {
      live = false;
    };
  }, [key, openedWith]);

  useEffect(() => {
    /* read the stored copy before writing */
    if (port === null || !checked || offer !== null || discarded.current) {
      return;
    }

    const timer = window.setTimeout(() => writeCopy(port, key, state, wrote), KEEP_DELAY_MS);

    return () => window.clearTimeout(timer);
  }, [port, checked, offer, key, state]);

  useEffect(
    () => () => {
      if (port !== null && checked && asking.current === null && !discarded.current) {
        writeCopy(port, key, latest.current, wrote);
      }
    },
    [port, checked, key, asking, latest],
  );

  function remove(): void {
    if (port !== null) {
      port.remove(key).catch((error: unknown) => report("removed", error));
    }
  }

  return {
    offer,
    dismiss: () => {
      setOffer(null);
      remove();
    },
    release: () => setOffer(null),
    discard: () => {
      discarded.current = true;
      remove();
    },
  };
}
