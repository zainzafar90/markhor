import { useMemo, type ReactElement } from "react";

import { StaticFigure } from "./iso-figure.tsx";
import { welcomePlaque } from "./welcome-plaque.ts";

const SIZE = { w: 240, h: 220 };

/* the Z on its plinth, standing on the window itself */
export function PlaqueFigure(): ReactElement {
  const art = useMemo(() => welcomePlaque(SIZE), []);

  return <StaticFigure art={art} size={SIZE} ground="window" />;
}
