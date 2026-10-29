import { useRef, type ReactElement } from "react";

import type { FieldVariant } from "./field-spec.ts";
import { useFieldPlayer } from "./use-field-player.ts";

/* decorative only: it never takes a click or a screen reader's attention */
export function OnboardingField(props: { variant: FieldVariant }): ReactElement {
  const box = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);

  useFieldPlayer(box, canvas, props.variant);

  return (
    <div ref={box} className="onboarding-field" data-variant={props.variant} aria-hidden="true">
      <canvas ref={canvas} />
    </div>
  );
}
