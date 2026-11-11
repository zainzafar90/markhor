import type { ReactElement } from "react";

import { Icon, MachineIcon } from "../art/icon.tsx";
import type { ThemeChoice } from "../theme/theme-choice.ts";

function SunIcon(): ReactElement {
  return (
    <Icon size={16}>
      <circle cx="12" cy="12" r="4" />
      <path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.6 5.6l1.4 1.4M17 17l1.4 1.4M18.4 5.6L17 7M7 17l-1.4 1.4" />
    </Icon>
  );
}

function MoonIcon(): ReactElement {
  return (
    <Icon size={16}>
      <path d="M20 14.5A8 8 0 0 1 9.5 4 8 8 0 1 0 20 14.5z" />
    </Icon>
  );
}

/* sits in the swatch slot of named themes */
export function PaletteModeIcon(props: { choice: ThemeChoice }): ReactElement {
  const glyphs = { light: <SunIcon />, dark: <MoonIcon /> };
  const glyph = props.choice.kind === "light" ? glyphs.light : glyphs.dark;

  return (
    <span className="palette-mode" aria-hidden="true">
      {props.choice.kind === "system" ? <MachineIcon size={16} /> : glyph}
    </span>
  );
}
