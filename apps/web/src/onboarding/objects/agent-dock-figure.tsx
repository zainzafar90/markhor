import { useMemo, type CSSProperties, type ReactElement } from "react";

import type { SocketView } from "../onboarding-object-state.ts";
import { dockBase, dockLed, dockRise, dockToken } from "./agent-dock.ts";
import { IsoFigure, ArtGroup } from "./iso-figure.tsx";
import { useArmed } from "./use-armed.ts";

const SIZE = { w: 620, h: 218 };

type SocketStyle = CSSProperties & { "--rise": number; "--n": number };

function socketStyle(rise: number, index: number): SocketStyle {
  return { "--rise": rise, "--n": index };
}

/* a token drops into its socket when found; a missing agent leaves it empty */
export function AgentDockFigure(props: { sockets: readonly SocketView[] }): ReactElement {
  const base = useMemo(() => dockBase(SIZE), []);
  const rise = useMemo(() => dockRise(SIZE), []);
  const armed = useArmed();
  const parts = useMemo(
    () =>
      props.sockets.map((socket, index) => ({
        led: dockLed(SIZE, index),
        token: dockToken(SIZE, index, socket.agent, socket.lit),
      })),
    [props.sockets],
  );

  return (
    <IsoFigure
      label="A dock with a socket for each agent; a token seats where Zenro found one"
      size={SIZE}
      ground="window"
      className="agent-dock"
    >
      <ArtGroup markup={base} />
      {props.sockets.map((socket, index) => (
        <ArtGroup
          key={`led-${socket.agent}`}
          className="dock-led"
          style={socketStyle(rise, index)}
          markup={parts[index]?.led ?? ""}
          data={{ "data-lit": String(armed && socket.lit) }}
        />
      ))}
      {props.sockets.map((socket, index) => (
        <ArtGroup
          key={socket.agent}
          className="dock-token"
          style={socketStyle(rise, index)}
          markup={parts[index]?.token ?? ""}
          data={{ "data-seat": armed ? socket.seat : "empty" }}
        />
      ))}
    </IsoFigure>
  );
}
