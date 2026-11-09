import { useMemo, useState, type ReactElement } from "react";

import type { ShareExport } from "../contract/transfer/share-contract.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { ShareActions } from "./share-actions.tsx";
import { buildShareFile, fileToShare, type BuiltFile } from "./share-file.ts";
import type { ShareTheme } from "./share-html-style.ts";
import { ShareOptionsForm } from "./share-options-form.tsx";
import { defaultOptions, rangeProblem, type ShareOptions } from "./share-options.ts";
import { SharePreview } from "./share-preview.tsx";
import { readShareTheme, resolveInPage } from "./share-theme.ts";
import { useHtmlRenderer, type RendererState } from "./use-html-renderer.ts";
import { useShareImageFetch } from "./image/use-share-image-fetch.ts";
import { useShareExport } from "./use-share-export.ts";
import { useShareTurns } from "./use-share-turns.ts";
import "../styles/share.css";

function currentTheme(): ShareTheme | null {
  const read = readShareTheme(resolveInPage(document));

  return read.kind === "ok" ? read.theme : null;
}

/* built once: review and every action share it */
function builtFor(
  result: ShareExport | null,
  theme: ShareTheme | null,
  renderer: RendererState,
): BuiltFile | null {
  if (result === null) {
    return null;
  }

  const format = result.body.kind === "items" ? "html" : "markdown";

  return buildShareFile(result, format, theme, renderer.kind === "ready" ? renderer.render : null);
}

export function ShareDialog(props: {
  envKey: string;
  conversationId: string;
  title: string;
  fromOrdinal: number | null;
  onClose(): void;
}): ReactElement {
  const [options, setOptions] = useState<ShareOptions>(() => defaultOptions(props.fromOrdinal));
  const turns = useShareTurns(props.envKey, props.conversationId);
  const view = useShareExport(props.envKey, props.conversationId, options);
  const theme = useMemo(() => currentTheme(), []);
  const result = view.kind === "ready" ? view.result : null;
  const items = result?.body.kind === "items" ? result.body.items : null;
  const fetchImage = useShareImageFetch(props.envKey, props.conversationId, options);
  const renderer = useHtmlRenderer(options.format === "html", items, fetchImage);
  const shown = view.kind === "loading" ? view.last : result;
  const built = useMemo(() => builtFor(shown, theme, renderer), [shown, theme, renderer]);
  const ready = view.kind === "ready" && rangeProblem(options.range) === null;
  const file = fileToShare(built, ready);

  return (
    <ModalDialog title="Share chat" wide onClose={props.onClose}>
      <div className="share-dialog">
        <p className="modal-text">
          “{props.title}” becomes a file you send yourself. Nothing is uploaded. Known keys and
          tokens are masked, but masking can miss things.
        </p>
        <ShareOptionsForm
          envKey={props.envKey}
          conversationId={props.conversationId}
          options={options}
          turns={turns}
          onChange={setOptions}
        />
        <SharePreview view={view} built={built} renderer={renderer} />
        <p className="share-note">
          Read the whole preview: you send exactly this file, and masking is best effort.
        </p>
        <ShareActions file={file} />
      </div>
    </ModalDialog>
  );
}
