import { useMemo, type CSSProperties, type ReactElement } from "react";

import { IsoFigure, ArtGroup } from "./iso-figure.tsx";
import type { DockAgent } from "./agent-marks.ts";
import { rackBase, rackCard, rackRise } from "./done-card-rack.ts";
import { useArmed } from "./use-armed.ts";

const SIZE = { w: 540, h: 220 };

type Rise = CSSProperties & { "--rise": number };

/* the Deck as a rack of six slots; the first card drops into slot one */
export function RackFigure(props: { filled: boolean; agent: DockAgent | null }): ReactElement {
  const base = useMemo(() => rackBase(SIZE, props.filled ? 1 : 0), [props.filled]);
  const card = useMemo(() => rackCard(SIZE, props.agent), [props.agent]);
  const rise = useMemo<Rise>(() => ({ "--rise": rackRise(SIZE) }), []);
  const armed = useArmed();
  const seat = armed && props.filled ? "seated" : "empty";

  return (
    <IsoFigure
      label={props.filled ? "The Deck, with a card in slot one" : "The Deck, six empty slots"}
      size={SIZE}
      ground="window"
      className="rack-figure"
    >
      <ArtGroup markup={base} />
      <ArtGroup className="rack-card" style={rise} markup={card} data={{ "data-seat": seat }} />
    </IsoFigure>
  );
}
