import type { CSSProperties, ReactElement } from "react";

import { Tooltip } from "../../../ui/tooltip.tsx";
import { clickPoint, revealTheme } from "../../../theme/theme-reveal.ts";
import type { Theme } from "../../../theme/theme-roles.ts";
import { themeStore } from "../../../theme/theme-store.ts";
import "./appearance-theme-orbs.css";

const ORB_COUNT = 5;

/* keeps the chosen theme visible in the row */
export function orbThemes(all: readonly Theme[], chosen: Theme | null | undefined): Theme[] {
  const head = all.slice(0, ORB_COUNT);

  if (!chosen || head.some((theme) => theme.name === chosen.name)) {
    return head;
  }

  return [...head.slice(0, ORB_COUNT - 1), chosen];
}

function Orb(props: { theme: Theme; chosen: boolean }): ReactElement {
  const { colors } = props.theme;

  return (
    <Tooltip label={props.theme.label}>
      <button
        type="button"
        className="theme-orb"
        aria-label={props.theme.label}
        aria-pressed={props.chosen}
        style={{ background: colors.bg, "--orb-dot": colors["accent-tint"] } as CSSProperties}
        onClick={(event) =>
          revealTheme(
            () => themeStore.choose({ kind: "named", name: props.theme.name }),
            clickPoint(event),
          )
        }
      />
    </Tooltip>
  );
}

export function ThemeOrbs(props: {
  themes: readonly Theme[];
  chosen: Theme | null | undefined;
  total: number;
  onAll(): void;
}): ReactElement {
  return (
    <div className="theme-orbs">
      {orbThemes(props.themes, props.chosen).map((theme) => (
        <Orb key={theme.name} theme={theme} chosen={theme.name === props.chosen?.name} />
      ))}
      <button type="button" className="theme-orbs-all" onClick={props.onAll}>
        All {props.total}
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <path d="m6 4 4 4-4 4" />
        </svg>
      </button>
    </div>
  );
}
