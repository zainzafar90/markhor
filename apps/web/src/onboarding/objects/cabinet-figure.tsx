import { useMemo, type CSSProperties, type ReactElement } from "react";

import { IsoFigure, ArtGroup } from "./iso-figure.tsx";
import { cabinetBase, cabinetDrawer, CABINET_LABEL, drawerSlide } from "./project-cabinet.ts";
import { useArmed } from "./use-armed.ts";

const SIZE = { w: 298, h: 300 };

type Slide = CSSProperties & { "--slide-x": number; "--slide-y": number };

/* the middle drawer slides out once a project is chosen */
export function CabinetFigure(props: { open: boolean }): ReactElement {
  const base = useMemo(() => cabinetBase(SIZE), []);
  const drawer = useMemo(() => cabinetDrawer(SIZE), []);
  const slide = useMemo<Slide>(() => {
    const [x, y] = drawerSlide(SIZE);

    return { "--slide-x": x, "--slide-y": y };
  }, []);
  const armed = useArmed();

  return (
    <IsoFigure label={CABINET_LABEL} size={SIZE} decorative className="cabinet-figure">
      <ArtGroup markup={base} />
      <ArtGroup
        className="cabinet-drawer"
        style={slide}
        markup={drawer}
        data={{ "data-open": String(armed && props.open) }}
      />
    </IsoFigure>
  );
}
