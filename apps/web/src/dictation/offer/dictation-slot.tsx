import { Suspense, type ReactElement } from "react";

import { MicIcon } from "../../art/icon.tsx";
import type { ComposerText } from "../../composer/use-composer-text.ts";
import { lazyWarm } from "../../ui/lazy/lazy-warm.ts";
import { useDictationOffer } from "./dictation-offer.ts";
import "../../styles/dictation.css";

type SlotProps = { draft: ComposerText; conversationId: string };

const mic = lazyWarm<SlotProps>(
  () => import("../dictation-mic.tsx").then((module) => module.DictationMic),
  { label: "dictation", failure: null },
);

/* holds the button's place while its code loads */
function MicPlaceholder(): ReactElement {
  return (
    <button
      type="button"
      className="control-trigger dictation-mic"
      tabIndex={-1}
      aria-hidden="true"
      inert
    >
      <MicIcon size={14} />
    </button>
  );
}

/* loads only where a recognizer exists */
export function DictationMic(props: SlotProps): ReactElement | null {
  const { offered, showMic } = useDictationOffer(props.conversationId);

  if (!offered) {
    return null;
  }

  mic.load().catch((error: unknown) => console.warn("markhor: dictation failed to load", error));

  return (
    <Suspense fallback={showMic ? <MicPlaceholder /> : null}>
      <mic.Pane {...props} />
    </Suspense>
  );
}
