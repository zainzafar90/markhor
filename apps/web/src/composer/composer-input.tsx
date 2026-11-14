import type { ClipboardEvent, KeyboardEvent, ReactElement, RefObject } from "react";

import { useNewLineHint } from "./keys/use-composer-placeholder.ts";
import { CodeBlockPreviews } from "./code-block/code-block-previews.tsx";
import { CodeLanguagePicker } from "./code-block/code-language-picker.tsx";
import { MentionChips } from "./mention/mention-chips.tsx";
import { PrChips } from "./pull/pr-chips.tsx";
import type { ComposerMenu } from "./menu/use-composer-menu.ts";
import type { ComposerText } from "./use-composer-text.ts";

export function ComposerInput(props: {
  id: string;
  inputRef: RefObject<HTMLTextAreaElement | null>;
  draft: ComposerText;
  menu: ComposerMenu;
  placeholder: string;
  onPaste(event: ClipboardEvent<HTMLTextAreaElement>): void;
  onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void;
}): ReactElement {
  const { draft, menu, inputRef } = props;
  const { handlers } = draft;
  const newLine = useNewLineHint();

  return (
    <div className="composer-field">
      <textarea
        ref={inputRef}
        id={props.id}
        className="composer-input"
        autoCorrect="off"
        autoCapitalize="off"
        spellCheck={false}
        rows={1}
        dir="auto"
        placeholder={props.placeholder}
        aria-description={newLine ?? undefined}
        value={draft.text}
        role="combobox"
        aria-autocomplete="list"
        aria-expanded={menu.open}
        aria-controls={menu.open ? menu.listId : undefined}
        aria-activedescendant={menu.open ? menu.optionId(menu.active) : undefined}
        onChange={handlers.onChange}
        onSelect={handlers.onSelect}
        onFocus={handlers.onFocus}
        onBlur={handlers.onBlur}
        onCompositionStart={handlers.onCompositionStart}
        onCompositionEnd={handlers.onCompositionEnd}
        onPaste={props.onPaste}
        onKeyDown={(event) => {
          handlers.onUndoKey(event);
          props.onKeyDown(event);
        }}
      />
      <CodeLanguagePicker draft={draft} />
      <CodeBlockPreviews draft={draft} />
      <MentionChips draft={draft} />
      <PrChips draft={draft} />
    </div>
  );
}
