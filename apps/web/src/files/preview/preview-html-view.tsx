import { useMemo, useState, type ReactElement } from "react";

import type { FileText } from "../../contract/workspace/folder-files-contract.ts";
import { buildHtmlPreview } from "./preview-html-doc.ts";
import "./file-preview.css";

/* scripts choice is per view, never stored */
export function FileHtmlView(props: { file: FileText }): ReactElement {
  const { file } = props;
  const [scripts, setScripts] = useState(false);
  const preview = useMemo(
    () => buildHtmlPreview({ text: file.text, truncated: file.truncated, scripts }),
    [file.text, file.truncated, scripts],
  );

  if (preview.kind === "too-large") {
    return <p className="panel-muted file-viewer-note">{preview.message}</p>;
  }

  return (
    <>
      <label className="file-html-scripts">
        <input type="checkbox" checked={scripts} onChange={(e) => setScripts(e.target.checked)} />
        Allow scripts
      </label>
      <iframe
        key={String(scripts)}
        className="file-html-frame"
        title={`Preview of ${file.path}`}
        sandbox={preview.sandbox}
        srcDoc={preview.srcdoc}
        referrerPolicy="no-referrer"
      />
    </>
  );
}
