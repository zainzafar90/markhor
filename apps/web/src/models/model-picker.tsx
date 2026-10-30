import { useRef, useState, type ReactElement } from "react";

import { CaretIcon } from "../art/icon.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import { useFanOutContext } from "../fan-out/fan-out-context.tsx";
import { compareMenuItems } from "../fan-out/fan-out-model-items.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { Menu, type MenuItem } from "../ui/menu.tsx";
import { chipLabel, DEFAULT_MODEL, listNote, modelChoices } from "./model-choices.ts";
import { ModelCustomInput } from "./model-custom-input.tsx";
import { modelMenuItems } from "./model-menu-items.ts";
import { useModelFavourites } from "./use-model-favourites.ts";
import type { ChatModel } from "./use-chat-model.ts";
import { useModelList } from "./use-model-list.ts";
import "../styles/model-picker.css";

const PICKER_ID = "composer-model-picker";

/* after the palette dialog closes and refocuses */
export function openModelPicker(): void {
  setTimeout(() => document.getElementById(PICKER_ID)?.click(), 0);
}

function triggerTitle(label: string, lastRun: string | null): string {
  return lastRun === null ? `Model: ${label}` : `Model: ${label} · last run used ${lastRun}`;
}

export function ModelPicker(props: {
  harness: Harness;
  chat: ChatModel;
  lastRun: string | null;
  /* desktop: the agent trigger is folded into this chip */
  onSwitchAgent?(): void;
  /* rows after the models, such as effort on a phone */
  extraItems?: readonly MenuItem[];
}): ReactElement {
  const { chat } = props;
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  /* the desktop chip names its model, so it needs the list */
  const [wanted, setWanted] = useState(props.onSwitchAgent !== undefined);
  const [custom, setCustom] = useState(false);
  const { list, refresh } = useModelList(props.harness, wanted);
  const choices = modelChoices(list, chat.shown);
  const label = chipLabel(list, choices, chat.shown);
  const note = listNote(list);
  const saving = chat.change.kind === "saving";
  const favourites = useModelFavourites(wanted);
  const compare = useFanOutContext();

  const items: MenuItem[] = modelMenuItems({
    harness: props.harness,
    choices,
    shown: chat.shown,
    favourites: favourites.list,
    choose: chat.choose,
    star: (model, favourite) => favourites.set(props.harness, model, favourite),
  }).map((item) => ({
    ...item,
    run: () => {
      item.run();
      trigger.current?.focus();
    },
  }));

  for (const problem of [note, favourites.problem]) {
    if (problem !== null) {
      items.push({ id: `note:${problem}`, label: problem, disabled: true, run: () => undefined });
    }
  }

  items.push({ id: "custom", label: "Custom model id…", run: () => setCustom(true) });

  if (props.onSwitchAgent) {
    items.push({ id: "switch-agent", label: "Switch agent…", run: props.onSwitchAgent });
  }

  items.push(...(props.extraItems ?? []));

  const menuItems = compareMenuItems(items, props.harness, compare);

  function closeCustom(): void {
    setCustom(false);
    requestAnimationFrame(() => trigger.current?.focus());
  }

  return (
    <>
      <button
        ref={trigger}
        id={PICKER_ID}
        type="button"
        className="model-trigger"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-busy={saving || undefined}
        aria-label={`${HARNESS_LABEL[props.harness]} model: ${label}. Change model`}
        title={triggerTitle(label, props.lastRun)}
        onPointerEnter={() => setWanted(true)}
        onFocus={() => setWanted(true)}
        onClick={() => {
          setWanted(true);
          refresh();
          favourites.refresh();
          setCustom(false);
          setOpen(true);
        }}
      >
        <HarnessMark harness={props.harness} />
        <span className="model-trigger-label">{label}</span>
        <CaretIcon size={11} />
      </button>
      {open && (
        <Menu
          label={`${HARNESS_LABEL[props.harness]} model`}
          items={menuItems}
          anchor={trigger}
          align="end"
          onClose={(refocus) => {
            setOpen(false);

            if (refocus) {
              trigger.current?.focus();
            }
          }}
        />
      )}
      {custom && (
        <ModelCustomInput
          initial={chat.shown === DEFAULT_MODEL ? "" : chat.shown}
          anchor={trigger}
          onSave={(model) => {
            chat.choose(model);
            closeCustom();
          }}
          onCancel={closeCustom}
          onDismiss={() => setCustom(false)}
        />
      )}
    </>
  );
}
