import type { KeyboardEvent } from "react";

import { keyedIndex } from "./model-picker-keys.ts";
import { nextRailKey } from "./model-picker-rail.tsx";
import type { PickerEntry } from "./model-picker-sections.ts";
import type { PickerAgents } from "./use-picker-agents.ts";
import type { PickerNav } from "./use-model-picker-nav.ts";

type SearchKeyContext = {
  nav: PickerNav;
  agents: PickerAgents;
  pick(entry: PickerEntry, shift: boolean): void;
  view(key: string): void;
  moved(): void;
};

function walkAgents(event: KeyboardEvent<HTMLInputElement>, context: SearchKeyContext): void {
  const { agents, view } = context;
  const next = nextRailKey(agents.groups, agents.shownKey, event.key === "ArrowRight");

  if (next !== null) {
    event.preventDefault();
    view(next);
  }
}

function enter(event: KeyboardEvent<HTMLInputElement>, context: SearchKeyContext): void {
  const { active } = context.nav;

  /* inside the composer form: Enter must not send */
  event.preventDefault();
  event.stopPropagation();

  if (active?.kind === "row" && active.row.star && (event.metaKey || event.ctrlKey)) {
    active.row.star.run();
  } else if (active) {
    context.pick(active, event.shiftKey);
  }
}

export function onPickerSearchKey(
  event: KeyboardEvent<HTMLInputElement>,
  context: SearchKeyContext,
): void {
  const { nav } = context;

  /* an empty field: left and right walk the agents */
  if (nav.query === "" && (event.key === "ArrowLeft" || event.key === "ArrowRight")) {
    walkAgents(event, context);
    return;
  }

  if (event.key === "Enter") {
    enter(event, context);
    return;
  }

  const next = keyedIndex(event.key, nav.activeIndex, nav.view.flat.length);

  if (next !== null) {
    event.preventDefault();
    context.moved();
    nav.moveTo(next);
  }
}
