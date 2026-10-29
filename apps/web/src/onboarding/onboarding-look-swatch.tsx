import type { CSSProperties, ReactElement } from "react";

import type { Roundness } from "../theme/roundness-store.ts";
import type { Theme } from "../theme/theme-roles.ts";
import type { LookShows } from "./onboarding-look-model.ts";

const RADIUS_PX: Record<Roundness, number> = { sharp: 4, soft: 10, round: 22 };

function ThemeHalf(props: { theme: Theme }): ReactElement {
  const c = props.theme.colors;

  return (
    <span className="look-half" style={{ background: c.bg }}>
      <span
        className="look-card"
        style={{ background: c["bg-raised"], borderColor: c["border-strong"] }}
      >
        <i style={{ background: c.text }} />
        <i style={{ background: c["text-muted"], width: "60%" }} />
        <b style={{ background: c.accent }} />
      </span>
    </span>
  );
}

export function ThemeSwatch(props: { shows: LookShows }): ReactElement {
  const { shows } = props;

  return (
    <span className="look-swatch" aria-hidden="true">
      {shows.kind === "one" ? (
        <ThemeHalf theme={shows.theme} />
      ) : (
        <>
          <ThemeHalf theme={shows.left} />
          <ThemeHalf theme={shows.right} />
        </>
      )}
    </span>
  );
}

export function RoundnessSwatch(props: { value: Roundness }): ReactElement {
  const style: CSSProperties = { borderTopLeftRadius: RADIUS_PX[props.value] };

  return (
    <span className="look-swatch look-radius" aria-hidden="true">
      <span className="look-corner" style={style} />
    </span>
  );
}
