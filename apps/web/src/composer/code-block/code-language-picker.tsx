import type { ReactElement } from "react";

import type { ComposerText } from "../use-composer-text.ts";
import {
  FENCE_LANGUAGES,
  fenceAtCaret,
  validLanguage,
  withFenceLanguage,
} from "./fence-language.ts";

export function CodeLanguagePicker(props: { draft: ComposerText }): ReactElement | null {
  const { draft } = props;
  const caret = draft.input.current?.selectionStart ?? draft.text.length;
  const fence = fenceAtCaret(draft.text, caret);

  if (fence === null) {
    return null;
  }

  const { language } = fence;
  const options =
    FENCE_LANGUAGES.includes(language) || language === ""
      ? FENCE_LANGUAGES
      : [language, ...FENCE_LANGUAGES];

  function pick(next: string): void {
    if (fence === null || !validLanguage(next)) {
      return;
    }

    const text = withFenceLanguage(draft.text, fence, next);
    const grown = text.length - draft.text.length;

    draft.set(text, caret > fence.lineEnd ? caret + grown : fence.lineEnd + grown);
    draft.input.current?.focus();
  }

  return (
    <label className="code-language">
      <span className="visually-hidden">Code language</span>
      <select value={language} onChange={(event) => pick(event.target.value)}>
        <option value="">No language</option>
        {options.map((name) => (
          <option key={name} value={name}>
            {name}
          </option>
        ))}
      </select>
    </label>
  );
}
