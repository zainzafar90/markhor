import {
  useEffect,
  useRef,
  useState,
  type ClipboardEvent,
  type DragEvent,
  type RefObject,
} from "react";

import { useAppSession } from "../app/app-context.tsx";
import { notePlainKey, pasteMarkdown } from "../composer/markdown-paste/markdown-paste.ts";
import { carriesFiles, namedFiles, pasteIntake, transferFiles } from "./attachment-intake.ts";

type AttachmentIntake = {
  dragging: boolean;
  notice: string | null;
  add(files: readonly File[]): void;
  notify(message: string): void;
  /* Mod+Shift+V pastes the next text inline */
  onKeyDown(event: InlineKey): void;
  onPaste(event: ClipboardEvent<HTMLTextAreaElement>): void;
  /* true: attached, so the caller inserts nothing */
  paste(data: DataTransfer | null): boolean;
  drop: {
    onDragOver(event: DragEvent<HTMLElement>): void;
    onDragLeave(event: DragEvent<HTMLElement>): void;
    onDrop(event: DragEvent<HTMLElement>): void;
  };
};

type InlineKey = Pick<KeyboardEvent, "metaKey" | "ctrlKey" | "shiftKey" | "key">;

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

  function paste(data: DataTransfer | null): boolean {
    const inline = Date.now() < inlineUntil.current;
    const intake = pasteIntake(
      { files: transferFiles(data), text: data?.getData("text") ?? "" },
      inline,
      Date.now(),
    );

    inlineUntil.current = 0;

    if (intake.kind === "inline") {
      setNotice(intake.notice);
      return false;
    }

    if (intake.kind === "files") {
      add(intake.files);
      return true;
    }

    staging.add(conversationId, [intake.file]);
    setNotice("Long paste attached as a text file. Cmd/Ctrl+Shift+V pastes it inline.");

    return true;
  }

  return {
    dragging,
    notice,
    add,
    paste,
    notify: setNotice,
    onKeyDown(event) {
      notePlainKey(event);
      const mod = event.metaKey || event.ctrlKey;

      if (mod && event.shiftKey && event.key.toLowerCase() === "v") {
        inlineUntil.current = Date.now() + INLINE_WINDOW_MS;
      }
    },
    onPaste(event) {
      if (pasteMarkdown(event, event.currentTarget)) {
        return;
      }

      if (paste(event.clipboardData)) {
        event.preventDefault();
      }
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
