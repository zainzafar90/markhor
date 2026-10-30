import { useRef, type ReactElement, type RefObject } from "react";

import type { FieldVariant } from "./field-spec.ts";
import { useFieldPlayer } from "./use-field-player.ts";

export function OnboardingField(props: {
  variant: FieldVariant;
  slot: RefObject<HTMLElement | null>;
}): ReactElement {
  const box = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);

  useFieldPlayer(box, canvas, props.variant, props.slot);

  return (
    <div ref={box} className="onboarding-field" data-variant={props.variant} aria-hidden="true">
      <canvas ref={canvas} />
    </div>
  );
}
