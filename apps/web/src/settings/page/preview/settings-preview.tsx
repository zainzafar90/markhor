import type { ReactElement } from "react";

import { MarkdownText } from "../../../markdown/blocks/markdown-text.tsx";

const SAMPLE = [
  "Here is how a reply reads. Names like `render()` sit inline with the text.",
  "",
  "```ts",
  "const greeting = `hello`;",
  "```",
].join("\n");

export function SettingsPreview(): ReactElement {
  return (
    <section className="settings-preview" aria-label="Preview">
      <MarkdownText slot="settings-preview" text={SAMPLE} streaming={false} />
    </section>
  );
}
