import type { ReactElement } from "react";

import type { FileText } from "../../contract/workspace/folder-files-contract.ts";
import { FileBody } from "../file-viewer-body.tsx";
import type { ViewerKind } from "../file-viewer-kind.ts";
import { FileMarkdownView } from "../file-viewer-markdown.tsx";
import { FileCsvView } from "./preview-csv-view.tsx";
import { FileHtmlView } from "./preview-html-view.tsx";
import { FileNotebookView } from "./preview-notebook-view.tsx";

export function FileTextBody(props: {
  file: FileText;
  kind: ViewerKind;
  source: boolean;
  conversationId: string;
  line: number | null;
  endLine: number | null;
}): ReactElement {
  const { file, kind } = props;

  if (!props.source && kind === "markdown") {
    return <FileMarkdownView conversationId={props.conversationId} file={file} />;
  }

  if (!props.source && kind === "html") {
    return <FileHtmlView file={file} />;
  }

  if (!props.source && kind === "csv") {
    return <FileCsvView file={file} />;
  }

  if (!props.source && kind === "notebook") {
    return <FileNotebookView conversationId={props.conversationId} file={file} />;
  }

  return <FileBody file={file} line={props.line} endLine={props.endLine} />;
}
