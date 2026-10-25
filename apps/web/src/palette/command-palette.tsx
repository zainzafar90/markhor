import { useEffect, useId, useRef, useState, type KeyboardEvent, type ReactElement } from "react";

import type { WorkspaceIndex } from "../shell/use-workspace-index.ts";
import { parseThemeChoice, serializeThemeChoice } from "../theme/theme-choice.ts";
import { themeStore } from "../theme/theme-store.ts";
import type { ActionState } from "./palette-actions.ts";
import { frecencyStorage, readFrecency, recordUse, writeFrecency } from "./palette-frecency.ts";
import type { PaletteCommands, PaletteItem } from "./palette-item.ts";
import { isListKey, nextActive, settleActive } from "./palette-keys.ts";
import { PaletteList } from "./palette-list.tsx";
import { flatItems, highlightQuery, paletteSections } from "./palette-model.ts";
import { escapeFrom, goBack, moveActive, openMenu, START_NAV, typeQuery } from "./palette-nav.ts";
import { frecencyKey, runTarget } from "./palette-run.ts";
import { PaletteStatus } from "./palette-status.tsx";
import { usePaletteSources } from "./use-palette-sources.ts";

const PLACEHOLDER = {
  root: "Search chats, projects and actions, or > for actions",
  "new-chat-in": "New chat in which project?",
  theme: "Pick a theme",
} as const;

export type CommandPaletteProps = {
  index: WorkspaceIndex;
  actions: ActionState;
  commands: PaletteCommands;
  onClose(): void;
};

/* a modal dialog sits in the top layer, above menus */
export function CommandPalette(props: CommandPaletteProps): ReactElement {
  const dialog = useRef<HTMLDialogElement>(null);
  const [nav, setNav] = useState(START_NAV);
  const [frecency] = useState(() => readFrecency(frecencyStorage(), Date.now()));
  const [now] = useState(Date.now);
  const listId = useId();
  const data = usePaletteSources(props.index, props.actions, nav.menu, nav.query);
  const sections = paletteSections(nav.menu, nav.query, data.sources, { frecency, now });
  const items = flatItems(sections);
  const disabled = items.map((item) => item.disabled);
  const active = settleActive(nav.active, disabled);
  const current = items[active];
  const optionId = (at: number): string => `${listId}-option-${at}`;

  useEffect(() => {
    const element = dialog.current;

    element?.showModal();
    return () => {
      element?.close();
      themeStore.endPreview();
    };
  }, []);

  const preview =
    nav.menu === "theme" && current?.target.kind === "theme"
      ? serializeThemeChoice(current.target.choice)
      : null;

  useEffect(() => {
    if (preview === null) {
      themeStore.endPreview();
    } else {
      themeStore.preview(parseThemeChoice(preview));
    }
  }, [preview]);

  function pick(item: PaletteItem | undefined): void {
    if (!item || item.disabled) {
      return;
    }

    const { target } = item;

    if (target.kind === "submenu") {
      setNav(openMenu(nav, target.menu));
      return;
    }

    writeFrecency(frecencyStorage(), recordUse(frecency, frecencyKey(item.key, target), now));

    if (target.kind === "theme") {
      themeStore.choose(target.choice);
      props.onClose();
      return;
    }

    props.onClose();
    runTarget(target, props.commands);
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (isListKey(event.key)) {
      event.preventDefault();
      setNav(moveActive(nav, nextActive(event.key, active, disabled)));
      return;
    }

    if (event.key === "Enter" && !event.nativeEvent.isComposing) {
      event.preventDefault();
      pick(current);
      return;
    }

    if (event.key === "Backspace" && nav.query === "" && nav.menu !== "root") {
      event.preventDefault();
      setNav(goBack(nav));
    }
  }

  function escape(): void {
    const outcome = escapeFrom(nav);

    if (outcome.kind === "close") {
      props.onClose();
    } else {
      setNav(outcome.nav);
    }
  }

  return (
    <dialog
      ref={dialog}
      className="palette"
      aria-label="Command palette"
      onClose={(event) => {
        /* dev StrictMode reopens; only a real close counts */
        if (!event.currentTarget.open) {
          props.onClose();
        }
      }}
      onCancel={(event) => {
        event.preventDefault();
        escape();
      }}
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          props.onClose();
        }
      }}
    >
      <input
        className="palette-input"
        type="text"
        role="combobox"
        aria-label={PLACEHOLDER[nav.menu]}
        aria-expanded="true"
        aria-controls={listId}
        aria-autocomplete="list"
        aria-activedescendant={current ? optionId(active) : undefined}
        placeholder={PLACEHOLDER[nav.menu]}
        autoComplete="off"
        spellCheck={false}
        autoFocus
        value={nav.query}
        onChange={(event) => setNav(typeQuery(nav, event.target.value))}
        onKeyDown={onKeyDown}
      />
      <PaletteList
        listId={listId}
        sections={sections}
        active={active}
        query={highlightQuery(nav.query)}
        optionId={optionId}
        onActive={(at) => setNav(moveActive(nav, at))}
        onPick={pick}
      />
      <PaletteStatus
        menu={nav.menu}
        query={nav.query}
        empty={items.length === 0}
        messages={data.messages}
        onRetry={data.retry}
      />
    </dialog>
  );
}
