import { useMemo, type ReactElement } from "react";

import { HeroFigure } from "../hero-figure.tsx";
import { markhorArt } from "./markhor-art.ts";

export function MarkhorFigure(): ReactElement {
  const art = useMemo(() => markhorArt(), []);

  return <HeroFigure art={art} className="hero-markhor" />;
}
