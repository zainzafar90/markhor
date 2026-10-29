import { useMemo, type ReactElement } from "react";

import type { Machine } from "../../onboarding-agents-model.ts";
import { HeroFigure } from "../hero-figure.tsx";
import { dockArt } from "./dock-art.ts";
import { dockLamps } from "./dock-lamp.ts";

export function AgentDock(props: { machines: readonly Machine[] }): ReactElement {
  const lamps = useMemo(() => dockLamps(props.machines), [props.machines]);
  const art = useMemo(() => dockArt(lamps), [lamps]);

  return <HeroFigure art={art} className="hero-dock" />;
}
