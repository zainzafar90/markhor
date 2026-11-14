import { Suspense, use, useMemo, useState, type ReactElement, type ReactNode } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { cachedThumbnail } from "../../attachments/thumbnail-cache.ts";
import { FileLinksContext } from "../../file-links/file-links-context.ts";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { cachedKeptImage } from "../../transcript/step-image/use-kept-image.ts";
import { LightboxContext, type LightboxApi } from "./lightbox-context.ts";
import { LazyLightbox } from "../lightbox-lazy.tsx";
import { pathShown } from "./lightbox-loaded.ts";
import {
  lightboxItemsOf,
  openingFor,
  type LightboxItem,
  type LoadedImages,
  type Opening,
} from "../items/lightbox-item.ts";

/* images of this chat open as one gallery */
export function LightboxProvider(props: {
  store: TranscriptStore;
  children: ReactNode;
}): ReactElement {
  const { store } = props;
  const session = useAppSession();
  const scope = use(FileLinksContext)?.scope ?? "";
  const [opening, setOpening] = useState<Opening | null>(null);
  const envKey = session.environment.key;

  const api = useMemo((): LightboxApi => {
    const loaded: LoadedImages = {
      sentThumb: (id) => cachedThumbnail(`${envKey}:${id}`),
      keptImage: (id) => cachedKeptImage(`${envKey}:${id}`),
      path: (path) => pathShown(scope, path),
    };

    return {
      open(item: LightboxItem): void {
        const blocks = store.blocks
          .order()
          .flatMap((id) => store.blocks.get(id) ?? [])
          .filter((block) => block.rewound === undefined);

        setOpening(openingFor(lightboxItemsOf(blocks, loaded), item));
      },
    };
  }, [store, envKey, scope]);

  return (
    <LightboxContext value={api}>
      {props.children}
      {opening !== null && (
        <Suspense fallback={null}>
          <LazyLightbox
            items={opening.items}
            start={opening.start}
            onClose={() => setOpening(null)}
          />
        </Suspense>
      )}
    </LightboxContext>
  );
}
