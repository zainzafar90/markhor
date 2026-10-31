import type { MouseEvent, ReactElement } from "react";

import type { LookOption } from "./onboarding-look-model.ts";

type Tone = { sky: string; land: string; line: string; orb: string };

/* a preview keeps its own colours in every theme */
const NIGHT: Tone = { sky: "#171717", land: "#202020", line: "#5ce0c0", orb: "#ededed" };
const DAY: Tone = { sky: "#ffffff", land: "#f1f1f1", line: "#171717", orb: "#f2b04a" };

const LINE = "M0 92L34 78L58 88L92 50L110 64L128 36L160 74";
const LAND = `${LINE}V120H0Z`;

function Scene(props: { tone: Tone; orbX: number; moon: boolean }): ReactElement {
  const { tone, orbX } = props;

  return (
    <>
      <rect width="160" height="120" fill={tone.sky} />
      <circle cx={orbX} cy="30" r="8" fill={tone.orb} />
      {props.moon && <circle cx={orbX + 4} cy="27" r="7" fill={tone.sky} />}
      <path d={LAND} fill={tone.land} />
      <path d={LINE} fill="none" stroke={tone.line} strokeWidth="1.5" strokeLinejoin="round" />
    </>
  );
}

/* night and day share one ridge */
function SplitScene(): ReactElement {
  return (
    <>
      <Scene tone={DAY} orbX={118} moon={false} />
      <svg width="80" height="120" viewBox="0 0 80 120">
        <Scene tone={NIGHT} orbX={40} moon />
      </svg>
    </>
  );
}

function LookArt(props: { optionKey: string }): ReactElement {
  const { optionKey } = props;

  return (
    <svg className="setup-look-art" viewBox="0 0 160 120" aria-hidden="true">
      {optionKey === "system" ? (
        <SplitScene />
      ) : (
        <Scene tone={optionKey === "light" ? DAY : NIGHT} orbX={48} moon={optionKey !== "light"} />
      )}
    </svg>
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
