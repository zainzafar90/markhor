import { memo, Suspense, use, useState, type ReactElement } from "react";

import "../../styles/rich-image.css";
import { LightboxContext } from "../../lightbox/chat/lightbox-context.ts";
import { urlItem } from "../../lightbox/items/lightbox-item.ts";
import { LazyLightbox } from "../../lightbox/lightbox-lazy.tsx";
import { useLocalImage } from "./rich-image-hooks.ts";
import { LocalMedia } from "../../media/rich-media-view.tsx";
import { mediaKind } from "../../media/rich-media-rules.ts";
import { remoteHost } from "./rich-image-rules.ts";
import { dataUrlBox, imageBoxStyle } from "./image/rich-image-box.ts";
import type { ImageSize } from "../../attachments/image-header.ts";

function Label(props: { text: string }): ReactElement {
  return <span className="md-image">{props.text}</span>;
}

function altLabel(alt: string): string {
  return `Image: ${alt || "untitled"}`;
}

function Shown(props: {
  src: string;
  alt: string;
  box: ImageSize | null;
  onBroken?: () => void;
}): ReactElement {
  const lightbox = use(LightboxContext);
  const [alone, setAlone] = useState(false);
  const item = urlItem(props.src, props.alt || "Image");

  /* outside a chat there is no gallery host */
  function open(): void {
    if (lightbox === null) {
      setAlone(true);
    } else {
      lightbox.open(item);
    }
  }

  return (
    <span className="rich-image">
      <button
        type="button"
        className="rich-image-open"
        aria-label={`Open image: ${props.alt || "untitled"}`}
        onClick={open}
      >
        <span
          className={props.box === null ? "rich-image-box rich-image-hold" : "rich-image-box"}
          style={imageBoxStyle(props.box)}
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
        </span>
      </button>
      {alone && (
        <Suspense fallback={null}>
          <LazyLightbox items={[item]} start={0} onClose={() => setAlone(false)} />
        </Suspense>
      )}
    </span>
  );
}

export const DataImage = memo(function DataImage(props: {
  href: string;
  alt: string;
}): ReactElement {
  return <Shown src={props.href} alt={props.alt} box={dataUrlBox(props.href)} />;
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
    return (
      <Shown src={props.href} alt={props.alt} box={null} onBroken={() => setState("broken")} />
    );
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
      return <Shown src={state.url} alt={props.alt} box={state.box} />;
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
