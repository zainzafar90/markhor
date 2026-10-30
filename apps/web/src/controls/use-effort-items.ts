import { DEFAULT_EFFORT } from "../contract/agent-controls-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import { useModelList } from "../models/use-model-list.ts";
import type { MenuItem } from "../ui/menu.tsx";
import { effortChoices, effortOptions } from "./effort-choices.ts";

/* effort rows for a menu; the list loads once wanted */
export function useEffortItems(
  harness: Harness,
  model: string,
  effort: ChatSetting,
  wanted: boolean,
): MenuItem[] {
  const { list } = useModelList(harness, wanted);
  const choices = effortChoices(list, harness, model);
  const items: MenuItem[] = effortOptions(choices, effort.shown).map((each) => ({
    id: `effort:${each}`,
    label: each === DEFAULT_EFFORT ? "Default" : each,
    checked: each === effort.shown,
    run: () => effort.choose(each),
  }));

  if (choices.kind !== "listed") {
    const note = choices.kind === "loading" ? "Loading levels…" : "No effort levels for this model";

    items.push({ id: "note", label: note, disabled: true, run: () => undefined });
  }

  return items;
}
