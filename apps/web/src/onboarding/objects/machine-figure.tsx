import { useMemo, type ReactElement } from "react";

import type { MachineForm } from "../onboarding-object-state.ts";
import { StaticFigure } from "./iso-figure.tsx";
import type { MachineLook } from "./machine-look.ts";
import { machineLaptop } from "./machine-laptop.ts";
import { machineMiniPc } from "./machine-minipc.ts";
import { machineRack } from "./machine-rack.ts";
import type { ObjectArt } from "./object-rig.ts";

const SIZE = { w: 232, h: 150 };

function artOf(form: MachineForm, look: MachineLook): ObjectArt {
  switch (form) {
    case "laptop": {
      return machineLaptop(look === "awake", SIZE);
    }
    case "rack": {
      return machineRack(look, SIZE);
    }
    case "minipc": {
      return machineMiniPc(look === "awake", SIZE);
    }
  }
}

/* dark machines dim; a machine being asked blinks its lights */
export function MachineFigure(props: { form: MachineForm; look: MachineLook }): ReactElement {
  const art = useMemo(() => artOf(props.form, props.look), [props.form, props.look]);

  return (
    <div className="machine-figure" data-dim={props.look === "dark"}>
      <StaticFigure art={art} size={SIZE} ground="window" />
    </div>
  );
}
