import type { CSSProperties, ReactElement } from "react";

import type { LookOption } from "./onboarding-look-model.ts";

const DARK = "#171717";
const LIGHT = "#ffffff";

/* a preview keeps its own colours in every theme */
function artColours(key: string): CSSProperties {
  const light = key === "light";
  const end = key === "system" || light ? LIGHT : DARK;

  return {
    "--look-bg": light ? LIGHT : DARK,
    "--look-end": end,
    "--look-line": light ? "#dcdcdc" : "#3a3a3a",
    "--look-accent": key.startsWith("named:") ? "#5ce0c0" : "var(--look-line)",
  } as CSSProperties;
}

/* a tiny window in the look it picks */
function LookTile(props: { option: LookOption; chosen: boolean; onPick(): void }): ReactElement {
  return (
    <button
      type="button"
      className="setup-look"
      aria-pressed={props.chosen}
      data-chosen={props.chosen}
      onClick={props.onPick}
    >
      <span className="setup-look-art" style={artColours(props.option.key)} aria-hidden="true">
        <span className="setup-look-side" />
        <span className="setup-look-main">
          <span />
          <span />
        </span>
      </span>
      {props.option.label}
    </button>
  );
}

export function LookTiles(props: {
  options: readonly LookOption[];
  chosen: string;
  onPick(option: LookOption): void;
}): ReactElement {
  return (
    <div className="setup-looks" role="group" aria-label="Look">
      {props.options.map((option) => (
        <LookTile
          key={option.key}
          option={option}
          chosen={option.key === props.chosen}
          onPick={() => props.onPick(option)}
        />
      ))}
    </div>
  );
}
