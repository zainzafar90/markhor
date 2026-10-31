import {
  useCallback,
  useEffect,
  useId,
  useRef,
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
} from "react";

import type { SegmentOption } from "../../ui/segmented.tsx";
import { useFollowAnchor } from "../../ui/menu-follow-anchor.ts";
import { useLatest } from "../../ui/use-latest.ts";
import { useMenuExit } from "../../ui/use-menu-exit.ts";
import { keyedIndex } from "./model-picker-keys.ts";
import { ModelPickerEffort, ModelPickerFoot, type FootAction } from "./model-picker-foot.tsx";
import { SearchGlyph } from "./model-picker-icons.tsx";
import { ModelPickerList } from "./model-picker-list.tsx";
import type { PickerEntry, PickerNote, PickerRow } from "./model-picker-sections.ts";
import { useModelPickerNav } from "./use-model-picker-nav.ts";
import { usePickerPlacement } from "./use-picker-placement.ts";
import "../../styles/model-picker-popover.css";

export type PickerEffort = {
  options: readonly SegmentOption<string>[];
  value: string;
  onChange(value: string): void;
};

/* combobox over a listbox: focus never leaves the search field */
export function ModelPickerPopover(props: {
  label: string;
  anchor: RefObject<HTMLElement | null>;
  agent: string;
  rows: readonly PickerRow[];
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
  const nav = useModelPickerNav(props.rows, props.agent);
  const { close, closing } = useMenuExit(root, props.onClose);
  const latest = useLatest({ close, onUseId: props.onUseId });
  const scrollToActive = useRef(true);
  const activeId = nav.active ? `${listId}-${nav.active.key}` : undefined;

  useFollowAnchor(root, anchor, "end", close, "above");

  usePickerPlacement(root, input, anchor, [
    nav.view,
    props.loading,
    props.notes,
    props.effort !== null,
    props.actions,
  ]);

  useEffect(() => {
    const active = activeId ? document.getElementById(activeId) : null;

    if (!scrollToActive.current || !active) {
      return;
    }

    scrollToActive.current = false;

    if (nav.activeIndex === 0) {
      active.closest(".model-pop-list")?.scrollTo({ top: 0 });
    } else {
      active.scrollIntoView({ block: "nearest" });
    }
  }, [activeId, nav.activeIndex]);

  const pick = useCallback((entry: PickerEntry, shift: boolean) => {
    const { close: exit, onUseId } = latest.current;

    if (entry.kind === "use") {
      if (entry.use.problem !== null) {
        return;
      }

      onUseId(entry.use.id);
    } else {
      entry.row.pick(shift);
    }

    exit(true);
  }, []);

  function onSearchKey(event: KeyboardEvent<HTMLInputElement>): void {
    if (closing.current || event.nativeEvent.isComposing) {
      return;
    }

    if (event.key === "Enter") {
      /* inside the composer form: Enter must not send */
      event.preventDefault();
      event.stopPropagation();

      if (nav.active?.kind === "row" && nav.active.row.star && (event.metaKey || event.ctrlKey)) {
        nav.active.row.star.run();
      } else if (nav.active) {
        pick(nav.active, event.shiftKey);
      }

      return;
    }

    const next = keyedIndex(event.key, nav.activeIndex, nav.view.flat.length);

    if (next !== null) {
      event.preventDefault();
      scrollToActive.current = true;
      nav.moveTo(next);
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
      role="dialog"
      aria-label={props.label}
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
      <div className="model-pop-search">
        <SearchGlyph />
        <input
          ref={input}
          type="text"
          role="combobox"
          className="model-pop-input"
          placeholder="Search models"
          aria-label="Search models"
          aria-expanded="true"
          aria-controls={listId}
          aria-activedescendant={activeId}
          aria-autocomplete="list"
          autoComplete="off"
          autoCorrect="off"
          autoCapitalize="none"
          spellCheck={false}
          enterKeyHint="go"
          maxLength={200}
          value={nav.query}
          onChange={(event) => {
            scrollToActive.current = true;
            nav.setQuery(event.target.value);
          }}
          onKeyDown={onSearchKey}
        />
      </div>
      <ModelPickerList
        view={nav.view}
        listId={listId}
        activeKey={nav.active?.key ?? null}
        loading={props.loading && nav.query === ""}
        notes={props.notes}
        onPick={pick}
        onHover={nav.select}
        onRetry={props.onRetry}
      />
      {props.effort && <ModelPickerEffort {...props.effort} />}
      <ModelPickerFoot
        actions={props.actions}
        onRun={(action) => {
          action.run();
          /* the next menu keeps focus */
          close(false);
        }}
      />
    </div>
  );
}
