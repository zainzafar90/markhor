import {
  useCallback,
  useId,
  useRef,
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
} from "react";

import { useFollowAnchor } from "../../ui/menu-follow-anchor.ts";
import { useLatest } from "../../ui/use-latest.ts";
import { useMenuExit } from "../../ui/use-menu-exit.ts";
import { ModelPickerEffort, type PickerEffort } from "./model-picker-effort-meter.tsx";
import { ModelPickerFoot, type FootAction } from "./model-picker-foot.tsx";
import { ModelPickerList } from "./model-picker-list.tsx";
import { toggleOlderOpen } from "./model-picker-older-store.ts";
import { ModelPickerRail } from "./model-picker-rail.tsx";
import { onPickerSearchKey } from "./model-picker-search-key.ts";
import { ModelPickerSearchField } from "./model-picker-search.tsx";
import {
  pickerEntryDisabled,
  type PickerEntry,
  type PickerNote,
  type PickerRow,
} from "./model-picker-sections.ts";
import { useModelPickerNav } from "./use-model-picker-nav.ts";
import { usePickerAgents } from "./use-picker-agents.ts";
import { useScrollToActive } from "./use-scroll-to-active.ts";
import { usePickerPlacement } from "./use-picker-placement.ts";
import type { AgentTab } from "../../handoff/handoff-agent-tabs.ts";
import "../../styles/model-picker-popover.css";
import "../../styles/model-picker-rail.css";

const NO_ROWS: readonly PickerRow[] = [];

type Handlers = { close(refocus: boolean): void; onUseId(id: string): void };

function pickEntry(handlers: RefObject<Handlers>, entry: PickerEntry, shift: boolean): void {
  const { close, onUseId } = handlers.current;

  if (pickerEntryDisabled(entry)) {
    return;
  }

  if (entry.kind === "older") {
    toggleOlderOpen();

    return;
  }

  if (entry.kind === "use") {
    onUseId(entry.use.id);
  } else {
    entry.row.pick(shift);
  }

  close(true);
}

/* combobox over listbox: focus stays in search */
export function ModelPickerPopover(props: {
  anchor: RefObject<HTMLElement | null>;
  agent: string;
  rows: readonly PickerRow[];
  tabs: readonly AgentTab[];
  loading: boolean;
  notes: readonly PickerNote[];
  effort: PickerEffort | null;
  actions: readonly FootAction[];
  onRetry(): void;
  onUseId(id: string): void;
  onClose(refocus: boolean): void;
}): ReactElement {
  const { anchor } = props;
  const root = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const listId = useId();
  const agents = usePickerAgents(props.tabs);
  const { other } = agents;
  const nav = useModelPickerNav(
    other ? NO_ROWS : props.rows,
    other?.label ?? props.agent,
    agents.more,
  );
  const { close, closing } = useMenuExit(root, props.onClose);
  const latest = useLatest({ close, onUseId: props.onUseId });
  const activeId = nav.active ? `${listId}-${nav.active.key}` : undefined;
  const moved = useScrollToActive(activeId, nav.activeIndex);

  useFollowAnchor(root, anchor, "end", close, "above");

  usePickerPlacement(root, input, anchor, [
    nav.view,
    props.loading,
    props.notes,
    props.effort !== null,
    props.actions,
  ]);

  const pick = useCallback(
    (entry: PickerEntry, shift: boolean) => pickEntry(latest, entry, shift),
    [latest],
  );

  function view(key: string): void {
    agents.view(key);
    nav.setQuery("");
    moved();
  }

  function onSearchKey(event: KeyboardEvent<HTMLInputElement>): void {
    if (!closing.current && !event.nativeEvent.isComposing) {
      onPickerSearchKey(event, {
        nav,
        agents,
        pick,
        view,
        moved,
      });
    }
  }

  function onRootKey(event: KeyboardEvent<HTMLDivElement>): void {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    }
  }

  return (
    <div
      ref={root}
      className="model-pop"
      data-rail={agents.groups.length > 1 || undefined}
      role="dialog"
      aria-label={`${props.agent} model`}
      popover="manual"
      onKeyDown={onRootKey}
      onMouseDown={(event) => {
        if (event.target !== input.current) {
          event.preventDefault();
        }
      }}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          close(false);
        }
      }}
    >
      <ModelPickerRail groups={agents.groups} shown={agents.shownKey} onView={view} />
      <div className="model-pop-main">
        <ModelPickerSearchField
          inputRef={input}
          listId={listId}
          activeId={activeId}
          value={nav.query}
          onChange={(value) => {
            moved();
            nav.setQuery(value);
          }}
          onKeyDown={onSearchKey}
        />
        <ModelPickerList
          view={nav.view}
          listId={listId}
          activeKey={nav.active?.key ?? null}
          loading={other === null && props.loading && nav.query === ""}
          notes={other === null ? props.notes : []}
          onPick={pick}
          onHover={nav.select}
          onRetry={props.onRetry}
        />
        {other === null && agents.blocked !== null && (
          <p className="model-pop-move">{agents.blocked}</p>
        )}
        {other === null && props.effort && <ModelPickerEffort {...props.effort} />}
        {other === null ? (
          <ModelPickerFoot
            actions={props.actions}
            onRun={(action) => {
              action.run();
              /* the next menu keeps focus */
              close(action.id !== "switch-agent");
            }}
          />
        ) : (
          <p className="model-pop-move">
            {agents.blocked ?? `Picking a model moves this chat to ${other.label}.`}
          </p>
        )}
      </div>
    </div>
  );
}
