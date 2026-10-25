import { useRef, useState, type ReactElement } from "react";

import { CaretIcon } from "../art/icon.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { Menu, type MenuItem } from "../ui/menu.tsx";
import { DEFAULT_MODEL, listNote, modelChoices, modelLabel } from "./model-choices.ts";
import { ModelCustomInput } from "./model-custom-input.tsx";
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
}): ReactElement {
  const { chat } = props;
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [wanted, setWanted] = useState(false);
  const [custom, setCustom] = useState(false);
  const { list, refresh } = useModelList(props.harness, wanted);
  const choices = modelChoices(list, chat.shown);
  const label = modelLabel(choices, chat.shown);
  const note = listNote(list);
  const saving = chat.change.kind === "saving";

  const items: MenuItem[] = choices.map((choice) => ({
    id: `model:${choice.id}`,
    label: choice.label,
    hint: choice.hint ?? undefined,
    checked: choice.id === chat.shown,
    run: () => {
      chat.choose(choice.id);
      trigger.current?.focus();
    },
  }));

  if (note !== null) {
    items.push({ id: "note", label: note, disabled: true, run: () => undefined });
  }

  items.push({ id: "custom", label: "Custom model id…", run: () => setCustom(true) });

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
          setCustom(false);
          setOpen(true);
        }}
      >
        <span className="model-trigger-label">{label}</span>
        <CaretIcon size={11} />
      </button>
      {open && (
        <Menu
          label={`${HARNESS_LABEL[props.harness]} model`}
          items={items}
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
