import { useMemo, useState, type ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";
import { ShareActions } from "./share-actions.tsx";
import type { ShareTheme } from "./share-html-style.ts";
import { ShareOptionsForm } from "./share-options-form.tsx";
import { defaultOptions, rangeProblem, type ShareOptions } from "./share-options.ts";
import { SharePreview } from "./share-preview.tsx";
import { readShareTheme, resolveInPage } from "./share-theme.ts";
import { useHtmlRenderer } from "./use-html-renderer.ts";
import { useShareExport } from "./use-share-export.ts";
import { useShareTurns } from "./use-share-turns.ts";
import "../styles/share.css";

function currentTheme(): ShareTheme | null {
  const read = readShareTheme(resolveInPage(document));

  return read.kind === "ok" ? read.theme : null;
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
  const { view, fetchFull } = useShareExport(props.envKey, props.conversationId, options);
  const theme = useMemo(() => currentTheme(), []);
  const result = view.kind === "ready" ? view.result : null;
  const items = result?.body.kind === "items" ? result.body.items : null;
  const renderer = useHtmlRenderer(options.format === "html", items);
  const ready = view.kind === "ready" && rangeProblem(options.range) === null;

  return (
    <ModalDialog title="Share chat" wide onClose={props.onClose}>
      <div className="share-dialog">
        <p className="modal-text">
          “{props.title}” becomes a file you send yourself. Nothing is uploaded, and keys and tokens
          are hidden.
        </p>
        <ShareOptionsForm
          envKey={props.envKey}
          conversationId={props.conversationId}
          options={options}
          turns={turns}
          onChange={setOptions}
        />
        <SharePreview view={view} theme={theme} renderer={renderer} />
        <p className="share-note">Check the preview: hiding values is best effort.</p>
        <ShareActions format={options.format} theme={theme} ready={ready} fetchFull={fetchFull} />
      </div>
    </ModalDialog>
  );
}
