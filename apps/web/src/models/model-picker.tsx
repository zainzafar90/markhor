import { Suspense, useEffect, useRef, useState, type ReactElement } from "react";

import { CaretIcon } from "../art/icon.tsx";
import { optionActions, type OptionField } from "../controls/agent-options.ts";
import { effortChoices } from "../controls/effort-choices.ts";
import { DEFAULT_EFFORT } from "../contract/agent/agent-controls-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { useChatGroupContext } from "../chat-group/chat-group-context.tsx";
import { compareMenuItems } from "../chat-group/chat-group-model-items.ts";
import { useAgentTabs, type AgentRailSource } from "../handoff/use-agent-tabs.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { rememberDefault, rememberedDefault } from "./default-model-memory.ts";
import { chipLabel, DEFAULT_MODEL, modelChoices } from "./model-choices.ts";
import { modelMenuItems } from "./model-menu-items.ts";
import { EffortMark } from "./effort/model-effort-mark.tsx";
import { effortLevel, effortLevels, effortWord } from "./picker/model-picker-effort.ts";
import type { FootAction } from "./picker/model-picker-foot.tsx";
import { pickerNotes } from "./picker/model-picker-notes.ts";
import { rowsFromItems } from "./picker/model-picker-sections.ts";
import { useModelFavourites } from "./use-model-favourites.ts";
import type { ChatModel } from "./use-chat-model.ts";
import type { ChatSetting } from "./use-chat-setting.ts";
import { useModelList } from "./use-model-list.ts";
import type { MenuItem } from "../ui/menu.tsx";
import "../styles/model-picker.css";
import { lazyPane } from "../ui/lazy-pane.tsx";

const PICKER_ID = "composer-model-picker";

const loadPopover = () => import("./picker/model-picker-popover.tsx");
const ModelPickerPopover = lazyPane(loadPopover, (module) => module.ModelPickerPopover);

/* after the palette dialog closes and refocuses */
export function openModelPicker(): void {
  setTimeout(() => document.getElementById(PICKER_ID)?.click(), 0);
}

function footActions(
  tabs: ReturnType<typeof useAgentTabs>,
  items: readonly MenuItem[],
  onSwitchAgent: (() => void) | undefined,
): FootAction[] {
  const compare = items.find((item) => item.id === "compare");
  const fresh = tabs.find((tab) => tab.current)?.fresh;
  const actions: FootAction[] = [];

  if (tabs.length > 1 && fresh) {
    actions.push({ id: "fresh", label: "Fresh session", run: fresh.run });
  } else if (tabs.length <= 1 && onSwitchAgent) {
    actions.push({ id: "switch-agent", label: "Switch agent…", run: onSwitchAgent });
  }

  if (compare) {
    actions.push({ ...compare, checked: compare.checked === true });
  }

  return actions;
}

function triggerTitle(label: string, lastRun: string | null): string {
  return lastRun === null ? `Model: ${label}` : `Model: ${label} · last run used ${lastRun}`;
}

export function ModelPicker(props: {
  harness: Harness;
  chat: ChatModel;
  effort: ChatSetting;
  options: Record<OptionField, ChatSetting>;
  lastRun: string | null;
  agentRail: AgentRailSource;
  /* the chat's project: OpenCode lists per folder */
  project?: string | null;
  /* why a live model change is refused */
  blocked?: string | null;
  /* desktop: agent trigger is folded into this chip */
  onSwitchAgent?(): void;
}): ReactElement {
  const { chat, harness } = props;
  const blocked = props.blocked ?? null;
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  /* desktop chip names its model, so needs list */
  const [wanted, setWanted] = useState(props.onSwitchAgent !== undefined);
  const [railWanted, setRailWanted] = useState(false);
  const tabs = useAgentTabs(props.agentRail, railWanted, props.project ?? null);
  const acpAgent = props.agentRail.current.acp_agent ?? null;
  const { list, refresh } = useModelList(harness, wanted, acpAgent, props.project ?? null);
  const choices = modelChoices(list, chat.shown);
  const onDefault = chat.shown === DEFAULT_MODEL;
  const ran = onDefault ? (props.lastRun ?? rememberedDefault(harness)) : null;
  const label = chipLabel(list, choices, chat.shown, ran);
  const favourites = useModelFavourites(railWanted);
  const compare = useChatGroupContext();
  const levels = effortLevels(effortChoices(list, harness, chat.shown), props.effort.shown);
  const effortText = effortWord(props.effort.shown, levels);

  useEffect(() => {
    if (onDefault && props.lastRun !== null) {
      rememberDefault(harness, props.lastRun);
    }
  }, [harness, onDefault, props.lastRun]);

  const saving = chat.change.kind === "saving" || props.effort.change.kind === "saving";

  const items = open
    ? compareMenuItems(
        modelMenuItems({
          harness,
          choices,
          shown: chat.shown,
          favourites: favourites.list,
          choose: chat.choose,
          star: (model, favourite) => favourites.set(harness, model, favourite),
        }),
        harness,
        compare,
        acpAgent,
      )
    : [];

  function want(): void {
    setWanted(true);
    setRailWanted(true);
    void loadPopover();
  }

  return (
    <>
      <button
        ref={trigger}
        id={PICKER_ID}
        type="button"
        className="model-picker-trigger"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-busy={saving || undefined}
        aria-label={`${HARNESS_LABEL[harness]} model: ${label}${effortText ? `, ${effortText}` : ""}. Change model`}
        title={triggerTitle(label, props.lastRun)}
        onPointerEnter={want}
        onFocus={want}
        onClick={() => {
          want();
          refresh();
          favourites.refresh();
          setOpen(true);
        }}
      >
        <HarnessMark harness={harness} acpAgent={acpAgent} label="" />
        <span className="model-picker-name">{label}</span>
        <EffortMark
          level={
            props.effort.shown === DEFAULT_EFFORT
              ? 0
              : effortLevel(props.effort.shown, levels ?? [])
          }
          text={effortText}
        />
        <CaretIcon size={10} />
      </button>
      {open && (
        <Suspense fallback={null}>
          <ModelPickerPopover
            anchor={trigger}
            agent={HARNESS_LABEL[harness]}
            rows={rowsFromItems(items).map((row) => ({ ...row, disabled: blocked !== null }))}
            tabs={tabs}
            loading={list.kind === "loading"}
            notes={pickerNotes(list, favourites.problem, blocked)}
            effort={
              levels && {
                options: levels,
                value: props.effort.shown,
                onChange: props.effort.choose,
              }
            }
            actions={[
              ...optionActions(harness, chat.shown, props.options),
              ...footActions(tabs, items, props.onSwitchAgent),
            ]}
            onRetry={() => {
              refresh();
              favourites.refresh();
            }}
            onUseId={blocked === null ? chat.choose : () => undefined}
            onClose={(refocus) => {
              setOpen(false);

              if (refocus) {
                trigger.current?.focus();
              }
            }}
          />
        </Suspense>
      )}
    </>
  );
}
