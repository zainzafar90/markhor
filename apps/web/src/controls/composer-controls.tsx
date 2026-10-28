import { useState, type ReactElement } from "react";

import { DEFAULT_EFFORT, PERMISSION_MODES } from "../contract/agent-controls-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { openAgentPicker } from "../handoff/handoff-open.ts";
import { ModelPicker } from "../models/model-picker.tsx";
import type { ChatModel } from "../models/use-chat-model.ts";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import { useModelList } from "../models/use-model-list.ts";
import type { MenuItem } from "../ui/menu.tsx";
import "../styles/composer-controls.css";
import { AGENT_SUPPORT, MODE_HINT, MODE_LABEL, MODE_SHORT, effortLabel } from "./agent-controls.ts";
import { EffortBars } from "./effort-bars.tsx";
import { ControlMenu } from "./control-menu.tsx";
import { effortChoices, effortOptions } from "./effort-choices.ts";
import type { ChatControls } from "./use-chat-controls.ts";

function effortShown(effort: string, desk: boolean): string {
  if (effort !== DEFAULT_EFFORT) {
    return desk ? `${effort.slice(0, 1).toUpperCase()}${effort.slice(1)}` : effort;
  }

  return desk ? "Default" : "Effort";
}

const saving = (setting: ChatSetting): boolean => setting.change.kind === "saving";

function EffortPicker(props: {
  harness: Harness;
  model: string;
  effort: ChatSetting;
  desk: boolean;
}) {
  const [wanted, setWanted] = useState(false);
  const { list } = useModelList(props.harness, wanted);
  const choices = effortChoices(list, props.harness, props.model);
  const items: MenuItem[] = effortOptions(choices, props.effort.shown).map((effort) => ({
    id: `effort:${effort}`,
    label: effort === DEFAULT_EFFORT ? "Default" : effort,
    checked: effort === props.effort.shown,
    run: () => props.effort.choose(effort),
  }));

  if (choices.kind !== "listed") {
    const note = choices.kind === "loading" ? "Loading levels…" : "No effort levels for this model";

    items.push({ id: "note", label: note, disabled: true, run: () => undefined });
  }

  return (
    <ControlMenu
      label="Effort"
      shown={effortShown(props.effort.shown, props.desk)}
      icon={props.desk ? <EffortBars /> : undefined}
      spoken={effortLabel(props.effort.shown)}
      items={items}
      busy={saving(props.effort)}
      onWanted={() => setWanted(true)}
    />
  );
}

function ModePicker(props: { harness: Harness; mode: ChatSetting }): ReactElement {
  const support = AGENT_SUPPORT[props.harness];
  const current = PERMISSION_MODES.find((mode) => mode === props.mode.shown) ?? support.native;

  if (support.modes.length === 1) {
    return (
      <span
        className="control-static"
        title={`${HARNESS_LABEL[props.harness]}: ${MODE_HINT[current]}`}
      >
        {MODE_LABEL[current]}
      </span>
    );
  }

  const items: MenuItem[] = support.modes.map((mode) => ({
    id: `mode:${mode}`,
    label: MODE_LABEL[mode],
    hint: MODE_HINT[mode],
    checked: mode === current,
    run: () => props.mode.choose(mode),
  }));

  return (
    <ControlMenu
      label="Permissions"
      shown={MODE_SHORT[current]}
      spoken={MODE_LABEL[current]}
      title={`${MODE_LABEL[current]}: ${MODE_HINT[current]}`}
      items={items}
      busy={saving(props.mode)}
    />
  );
}

export function PlanToggle(props: { plan: ChatSetting }): ReactElement {
  const on = props.plan.shown === "on";

  return (
    <button
      type="button"
      className="control-trigger control-toggle"
      aria-pressed={on}
      aria-busy={saving(props.plan) || undefined}
      title={on ? "Plan mode: the agent plans and does not edit" : "Turn on plan mode"}
      onClick={() => props.plan.choose(on ? "off" : "on")}
    >
      Plan
    </button>
  );
}

/* agent · model · effort · mode, one line */
export function ComposerControls(props: {
  harness: Harness;
  chat: ChatModel;
  controls: ChatControls;
  lastRun: string | null;
  agent: ReactElement;
  /* desktop: one model chip, plan toggle lives in the "…" menu */
  desk?: boolean;
}): ReactElement {
  const { harness, chat, controls } = props;
  const desk = props.desk === true;

  return (
    <span className="composer-controls">
      {desk ? (
        <span className="model-chip">
          {props.agent}
          <ModelPicker
            harness={harness}
            chat={chat}
            lastRun={props.lastRun}
            onSwitchAgent={openAgentPicker}
          />
        </span>
      ) : (
        <>
          {props.agent}
          <ModelPicker harness={harness} chat={chat} lastRun={props.lastRun} />
        </>
      )}
      <EffortPicker harness={harness} model={chat.shown} effort={controls.effort} desk={desk} />
      <ModePicker harness={harness} mode={controls.mode} />
      {!desk && AGENT_SUPPORT[harness].plan && <PlanToggle plan={controls.plan} />}
    </span>
  );
}
