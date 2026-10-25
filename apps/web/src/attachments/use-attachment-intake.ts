import {
  useEffect,
  useRef,
  useState,
  type ClipboardEvent,
  type DragEvent,
  type KeyboardEvent,
  type RefObject,
} from "react";

import { useAppSession } from "../app/app-context.tsx";
import { carriesFiles, namedFiles, pasteIntake, transferFiles } from "./attachment-intake.ts";

export type AttachmentIntake = {
  dragging: boolean;
  notice: string | null;
  add(files: readonly File[]): void;
  notify(message: string): void;
  /* Mod+Shift+V pastes the next text inline */
  onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void;
  onPaste(event: ClipboardEvent<HTMLTextAreaElement>): void;
  drop: {
    onDragOver(event: DragEvent<HTMLElement>): void;
    onDragLeave(event: DragEvent<HTMLElement>): void;
    onDrop(event: DragEvent<HTMLElement>): void;
  };
};

const INLINE_WINDOW_MS = 1_000;

/* paste, drop and keyboard images; never blocks typing */
export function useAttachmentIntake(
  conversationId: string,
  input: RefObject<HTMLTextAreaElement | null>,
): AttachmentIntake {
  const { staging } = useAppSession();
  const [dragging, setDragging] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const inlineUntil = useRef(0);

  function add(files: readonly File[]): void {
    setNotice(null);
    staging.add(conversationId, namedFiles(files, Date.now()));
  }

  /* Android keyboards insert images as input */
  useEffect(() => {
    const box = input.current;

    if (box === null) {
      return;
    }

    const onBeforeInput = (event: InputEvent): void => {
      const files = transferFiles(event.dataTransfer);

      if (files.length > 0) {
        event.preventDefault();
        staging.add(conversationId, namedFiles(files, Date.now()));
      }
    };

    box.addEventListener("beforeinput", onBeforeInput);
    return () => box.removeEventListener("beforeinput", onBeforeInput);
  }, [conversationId, input, staging]);

  return {
    dragging,
    notice,
    add,
    notify: setNotice,
    onKeyDown(event) {
      const mod = event.metaKey || event.ctrlKey;

      if (mod && event.shiftKey && event.key.toLowerCase() === "v") {
        inlineUntil.current = Date.now() + INLINE_WINDOW_MS;
      }
    },
    onPaste(event) {
      const inline = Date.now() < inlineUntil.current;
      const intake = pasteIntake(
        { files: transferFiles(event.clipboardData), text: event.clipboardData.getData("text") },
        inline,
        Date.now(),
      );

      inlineUntil.current = 0;

      if (intake.kind === "inline") {
        setNotice(intake.notice);
        return;
      }

      event.preventDefault();

      if (intake.kind === "files") {
        add(intake.files);
        return;
      }

      staging.add(conversationId, [intake.file]);
      setNotice("Long paste attached as a text file. Cmd/Ctrl+Shift+V pastes it inline.");
    },
    drop: {
      onDragOver(event) {
        if (carriesFiles(event.dataTransfer)) {
          event.preventDefault();
          setDragging(true);
        }
      },
      onDragLeave(event) {
        const next = event.relatedTarget;

        if (!(next instanceof Node) || !event.currentTarget.contains(next)) {
          setDragging(false);
        }
      },
      onDrop(event) {
        const files = transferFiles(event.dataTransfer);

        setDragging(false);

        if (files.length > 0) {
          event.preventDefault();
          add(files);
        }
      },
    },
  };
}
