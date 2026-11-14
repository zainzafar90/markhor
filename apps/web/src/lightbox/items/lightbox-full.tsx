import type { ReactElement } from "react";

import type { LightboxItem } from "./lightbox-item.ts";
import { useAttachmentFull, useFileFull, usePathFull, type Full } from "./use-lightbox-full.ts";

type Render = (full: Full) => ReactElement;

function AttachmentFull(props: { id: string; render: Render }): ReactElement {
  return props.render(useAttachmentFull(props.id));
}

function PathFull(props: { path: string; render: Render }): ReactElement {
  return props.render(usePathFull(props.path));
}

function FileFull(props: {
  source: Extract<LightboxItem["source"], { kind: "file" }>;
  render: Render;
}): ReactElement {
  const { conversationId, path, rootId } = props.source;

  return props.render(useFileFull(conversationId, path, rootId));
}

/* one loader per source kind; hooks stay unconditional */
export function LightboxFull(props: { item: LightboxItem; render: Render }): ReactElement {
  const { source } = props.item;

  switch (source.kind) {
    case "url": {
      return props.render({ kind: "ready", url: source.url });
    }
    case "attachment": {
      return <AttachmentFull id={source.id} render={props.render} />;
    }
    case "path": {
      return <PathFull path={source.path} render={props.render} />;
    }
    case "file": {
      return <FileFull source={source} render={props.render} />;
    }
  }
}
