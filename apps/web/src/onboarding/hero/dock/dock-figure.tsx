import { useMemo, type CSSProperties, type ReactElement } from "react";

import type { Machine } from "../../onboarding-agents-model.ts";
import { HeroFigure } from "../hero-figure.tsx";
import { dockArt } from "./dock-art.ts";
import { dockEntries } from "./dock-lamp.ts";

export function AgentDock(props: { machines: readonly Machine[] }): ReactElement {
  const entries = useMemo(() => dockEntries(props.machines), [props.machines]);
  const art = useMemo(() => dockArt(entries), [entries]);
  const style = { "--dock-w": art.view.w } as CSSProperties;

  return <HeroFigure art={art} className="hero-dock" style={style} />;
}
