import type { MouseEvent, ReactElement } from "react";

import type { LookOption } from "./onboarding-look-model.ts";

/* the setup ridge, in the colours of each look */
function LookArt(props: { optionKey: string }): ReactElement {
  return (
    <span className="setup-look-art" data-look={props.optionKey} aria-hidden="true">
      <span
        className="setup-look-scene"
        data-tone={props.optionKey === "light" ? "day" : "night"}
      />
      {props.optionKey === "system" && <span className="setup-look-scene" data-tone="day" />}
    </span>
  );
}

function LookTile(props: {
  option: LookOption;
  chosen: boolean;
  onPick(event: MouseEvent<HTMLButtonElement>): void;
}): ReactElement {
  return (
    <button
      type="button"
      className="setup-look"
      aria-pressed={props.chosen}
      data-chosen={props.chosen}
      onClick={props.onPick}
    >
      <LookArt optionKey={props.option.key} />
      {props.option.label}
    </button>
  );
}

export function LookTiles(props: {
  options: readonly LookOption[];
  chosen: string;
  onPick(option: LookOption, event: MouseEvent<HTMLButtonElement>): void;
}): ReactElement {
  return (
    <div className="setup-looks" role="group" aria-label="Look">
      {props.options.map((option) => (
        <LookTile
          key={option.key}
          option={option}
          chosen={option.key === props.chosen}
          onPick={(event) => props.onPick(option, event)}
        />
      ))}
    </div>
  );
}
