import { memo, use, type ReactElement } from "react";

import "../styles/rich-image.css";
import { FileLinksContext } from "../file-links/file-links-context.ts";
import { localImagePlan } from "../markdown/blocks/rich-image-rules.ts";
import type { MediaLinkRead, MediaRead } from "./media-api.ts";
import { useMediaSource } from "./rich-media-hooks.ts";
import { mediaName, type MediaKind } from "./rich-media-rules.ts";

function Label(props: { text: string }): ReactElement {
  return <span className="md-image">{props.text}</span>;
}

function Player(props: {
  kind: MediaKind;
  path: string;
  name: string;
  read: MediaRead;
  link: MediaLinkRead | null;
}): ReactElement {
  const source = useMediaSource(props.read, props.path, props.link);
  const { load } = source;

  if (load.kind === "ready") {
    return props.kind === "video" ? (
      <video
        className="rich-media-video"
        src={load.url}
        controls
        aria-label={props.name}
        onError={source.playerFailed}
      />
    ) : (
      <audio
        className="rich-media-audio"
        src={load.url}
        controls
        aria-label={props.name}
        onError={source.playerFailed}
      />
    );
  }

  if (load.kind === "failed") {
    return <Label text={`Could not load ${props.name}: ${load.message}`} />;
  }

  return (
    <button
      type="button"
      className="rich-image-chip"
      aria-busy={load.kind === "loading"}
      disabled={load.kind === "loading"}
      onClick={source.start}
    >
      {`Play ${props.kind}: ${props.name}`}
    </button>
  );
}

export const LocalMedia = memo(function LocalMedia(props: {
  kind: MediaKind;
  path: string;
  alt: string;
}): ReactElement {
  const links = use(FileLinksContext);
  const read = links?.readMedia ?? null;
  const name = props.alt || mediaName(props.path);
  const plan = localImagePlan(
    { links: links !== null, index: links?.index ?? null, canRead: read !== null },
    props.path,
  );

  if (plan.kind === "not_found") {
    return <Label text={`Not found: ${plan.path}`} />;
  }

  if (plan.kind !== "read" || read === null) {
    return <Label text={name} />;
  }

  return (
    <Player
      kind={props.kind}
      path={plan.path}
      name={name}
      read={read}
      link={links?.linkMedia ?? null}
    />
  );
});
