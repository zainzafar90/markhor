import { useEffect, useId, useRef, useState, type KeyboardEvent, type ReactElement } from "react";

import { useDrawerScope } from "../shell/use-shell-width.ts";
import type { WorkspaceIndex } from "../shell/use-workspace-index.ts";
import { parseThemeChoice, serializeThemeChoice } from "../theme/theme-choice.ts";
import { themeStore } from "../theme/theme-store.ts";
import type { ActionState } from "./palette-actions.ts";
import { frecencyStorage, readFrecency, recordUse, writeFrecency } from "./palette-frecency.ts";
import type { PaletteCommands, PaletteItem } from "./palette-item.ts";
import { nextActive, paletteKey, settleActive } from "./palette-keys.ts";
import { PaletteHead } from "./palette-head.tsx";
import { PaletteList } from "./palette-list.tsx";
import { flatItems, highlightQuery, rememberSections } from "./palette-model.ts";
import { escapeFrom, goBack, moveActive, openMenu, START_NAV, typeQuery } from "./palette-nav.ts";
import { PLACEHOLDER, placeholderFor } from "./palette-placeholder.ts";
import { frecencyKey, runTarget, sideChatTarget } from "./palette-run.ts";
import { PaletteStatus } from "./palette-status.tsx";
import { usePaletteSources } from "./use-palette-sources.ts";

type CommandPaletteProps = {
  index: WorkspaceIndex;
  actions: ActionState;
  commands: PaletteCommands;
  onClose(): void;
};

/* modal dialog: top layer, above menus */
export function CommandPalette(props: CommandPaletteProps): ReactElement {
  const dialog = useRef<HTMLDialogElement>(null);
  const [nav, setNav] = useState(START_NAV);
  const [context] = useState(() => ({
    frecency: readFrecency(frecencyStorage(), Date.now()),
    now: Date.now(),
  }));
  const [sectionsFor] = useState(rememberSections);
  const listId = useId();
  const phone = useDrawerScope() === "phone";
  const data = usePaletteSources(props.index, props.actions, nav.menu, nav.query);
  const sections = sectionsFor(nav.menu, nav.query, data.sources, context);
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

    const used = recordUse(context.frecency, frecencyKey(item.key, target), context.now);

    writeFrecency(frecencyStorage(), used);

    if (target.kind === "theme") {
      themeStore.choose(target.choice);
      props.onClose();
      return;
    }

    props.onClose();
    runTarget(target, props.commands, highlightQuery(nav.query));
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    const canGoBack = nav.query === "" && nav.menu !== "root";
    const action = paletteKey(event.key, event.nativeEvent.isComposing, canGoBack);

    if (action.kind === "none") {
      return;
    }

    event.preventDefault();

    if (action.kind === "move") {
      setNav(moveActive(nav, nextActive(action.key, active, disabled)));
    } else if (action.kind === "pick") {
      const side = event.shiftKey ? sideChatTarget(current) : null;

      if (side === null) {
        pick(current);
      } else {
        props.onClose();
        props.commands.openChatBeside(side.conversationId);
      }
    } else {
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
      <PaletteHead
        label={PLACEHOLDER[nav.menu]}
        placeholder={placeholderFor(nav.menu, phone)}
        listId={listId}
        activeId={current ? optionId(active) : undefined}
        query={nav.query}
        inSubmenu={nav.menu !== "root"}
        onQuery={(query) => setNav(typeQuery(nav, query))}
        onKeyDown={onKeyDown}
        onBack={() => setNav(goBack(nav))}
        onClose={props.onClose}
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
        input={{
          menu: nav.menu,
          query: nav.query,
          empty: items.length === 0,
          messages: data.messages,
          projects: data.projects,
          files: data.files,
          bookmarks: data.bookmarks,
        }}
        onRetry={data.retry}
      />
    </dialog>
  );
}
