import { useMemo, type ReactElement } from "react";

import { StaticFigure } from "./iso-figure.tsx";
import type { MachineLook } from "./machine-look.ts";
import { machineMiniPc } from "./machine-minipc.ts";

const SIZE = { w: 232, h: 150 };

export function MachineFigure(props: { look: MachineLook }): ReactElement {
  const art = useMemo(() => machineMiniPc(props.look, SIZE), [props.look]);

  return (
    <div className="machine-figure" data-dim={props.look === "dark"}>
      <StaticFigure art={art} size={SIZE} ground="window" />
    </div>
  );
}
