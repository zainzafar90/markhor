import { useRef, type ReactElement } from "react";

import { PaperclipIcon } from "../art/icon.tsx";
import { Tooltip } from "../ui/tooltip.tsx";

/* the keyboard path for drop and paste */
export function AttachmentPicker(props: { onFiles(files: File[]): void }): ReactElement {
  const input = useRef<HTMLInputElement>(null);

  return (
    <>
      <Tooltip label="Attach files or images (or paste, or drop)">
        <button
          type="button"
          className="control-trigger composer-attach"
          aria-label="Attach files or images"
          onClick={() => input.current?.click()}
        >
          <PaperclipIcon size={14} />
        </button>
      </Tooltip>
      <input
        ref={input}
        type="file"
        multiple
        accept="image/*,.heic,.heif,*/*"
        className="visually-hidden"
        tabIndex={-1}
        aria-hidden="true"
        data-testid="attachment-input"
        onChange={(event) => {
          const files = [...(event.target.files ?? [])];

          event.target.value = "";

          if (files.length > 0) {
            props.onFiles(files);
          }
        }}
      />
    </>
  );
}
