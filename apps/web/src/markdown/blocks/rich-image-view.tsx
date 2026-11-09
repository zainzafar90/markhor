import { memo, useState, type ReactElement } from "react";

import "../../styles/rich-image.css";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { useLocalImage } from "./rich-image-hooks.ts";
import { LocalMedia } from "../../media/rich-media-view.tsx";
import { mediaKind } from "../../media/rich-media-rules.ts";
import { remoteHost } from "./rich-image-rules.ts";

function Label(props: { text: string }): ReactElement {
  return <span className="md-image">{props.text}</span>;
}

function altLabel(alt: string): string {
  return `Image: ${alt || "untitled"}`;
}

function Shown(props: { src: string; alt: string; onBroken?: () => void }): ReactElement {
  const [open, setOpen] = useState(false);

  return (
    <span className="rich-image">
      <button
        type="button"
        className="rich-image-open"
        aria-label={`Open image: ${props.alt || "untitled"}`}
        onClick={() => setOpen(true)}
      >
        <img
          className="rich-image-img"
          src={props.src}
          alt={props.alt}
          loading="lazy"
          decoding="async"
          referrerPolicy="no-referrer"
          onError={props.onBroken}
        />
      </button>
      {open && (
        <ModalDialog title={props.alt || "Image"} onClose={() => setOpen(false)} wide>
          <img className="image-viewer-image" src={props.src} alt={props.alt} />
        </ModalDialog>
      )}
    </span>
  );
}

export const DataImage = memo(function DataImage(props: {
  href: string;
  alt: string;
}): ReactElement {
  return <Shown src={props.href} alt={props.alt} />;
});

export const RemoteImage = memo(function RemoteImage(props: {
  href: string;
  alt: string;
}): ReactElement {
  const [state, setState] = useState<"chip" | "loading" | "broken">("chip");
  const host = remoteHost(props.href);

  if (host === null) {
    return <Label text={altLabel(props.alt)} />;
  }

  if (state === "broken") {
    return <Label text={`Image could not load from ${host}`} />;
  }

  if (state === "loading") {
    return <Shown src={props.href} alt={props.alt} onBroken={() => setState("broken")} />;
  }

  return (
    <button
      type="button"
      className="rich-image-chip"
      aria-label={`Load image from ${host}: ${props.alt || "untitled"}`}
      onClick={() => setState("loading")}
    >
      Load image from {host}
    </button>
  );
});

const LocalPicture = memo(function LocalPicture(props: {
  path: string;
  alt: string;
}): ReactElement {
  const state = useLocalImage(props.path);

  switch (state.kind) {
    case "ready": {
      return <Shown src={state.url} alt={props.alt} />;
    }
    case "not_found": {
      return <Label text={`Image not found: ${state.path}`} />;
    }
    case "offline": {
      return <Label text="Image unavailable offline" />;
    }
    case "unavailable": {
      return <Label text={`Image unavailable: ${state.message}`} />;
    }
    case "label":
    case "loading": {
      return <Label text={altLabel(props.alt)} />;
    }
  }
});

export const LocalImage = memo(function LocalImage(props: {
  path: string;
  alt: string;
}): ReactElement {
  const kind = mediaKind(props.path);

  return kind === null ? (
    <LocalPicture path={props.path} alt={props.alt} />
  ) : (
    <LocalMedia kind={kind} path={props.path} alt={props.alt} />
  );
});
