import type { DragEvent, KeyboardEvent, ReactElement } from "react";

import { BackgroundMark } from "../../background/background-mark.tsx";
import { AppSessionContext } from "../../app/app-context.tsx";
import { useSidebarActions } from "../../conversations/sidebar-actions.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { chatStatus } from "../../status/chat-status.ts";
import { StatusLabel } from "../../status/status-ring.tsx";
import { todoSummary } from "../../todo/todo-model.ts";
import { useTodoLoad } from "../../todo/use-todo-list.ts";
import { AwayTag } from "../away/deck-away-tag.tsx";
import type { AwayReason } from "../away/away-reason.ts";
import { asksYou, DeckCardAsk } from "./deck-card-ask.tsx";
import { HarnessMark } from "../../harness/harness-mark.tsx";
import { DeckStatusExtras } from "./deck-card-status.tsx";
import { DeckCardTime } from "./deck-card-time.tsx";
import { DeckCardMenu } from "../menu/deck-card-menu.tsx";
import { isMenuKey } from "../menu/deck-menu-key.ts";
import { useDeckMenu, type DeckMenuControl } from "../menu/use-deck-menu.ts";
import { DeckMachineMark } from "../machine/deck-machine-mark.tsx";
import { useDeckBranch } from "./use-deck-branch.ts";
import "./deck-branch.css";
import { slotKey } from "../state/deck-model.ts";
import { DeckCardPlace } from "../machine/deck-card-place.tsx";
import "./deck-card.css";

type DeckCardHandlers = {
  onOpen(): void;
  onShelve(): void;
  onMove(step: 1 | -1): void;
  onDragStart(event: DragEvent): void;
  onDragOver(event: DragEvent): void;
  onDrop(event: DragEvent): void;
  onPeekEnter(card: HTMLElement): void;
  onPeekLeave(): void;
  onPeekKey(card: HTMLElement): void;
  onMenuOpen(): void;
};

type DeckCardProps = DeckCardHandlers & {
  row: ChatRow;
  current: boolean;
  now: number;
  /* set when the chat lives on another machine */
  remote: string | null;
  away: AwayReason | null;
  /* the ⌘1–⌘6 number; null past the sixth card */
  slot: number | null;
};

type CardBodyProps = DeckCardProps & { menu: DeckMenuControl };

function moveStep(event: KeyboardEvent): 1 | -1 | null {
  if (!event.altKey) {
    return null;
  }

  if (event.key === "ArrowUp") {
    return -1;
  }

  return event.key === "ArrowDown" ? 1 : null;
}

function CardBody(props: CardBodyProps): ReactElement {
  const { row, now } = props;
  const actions = useSidebarActions();
  const branch = useDeckBranch(row);
  const plan = useTodoLoad(row.id);
  const items = plan.items;
  const summary = todoSummary(items);
  const status = chatStatus(row);
  const progress = summary.total === 0 ? null : summary.done / summary.total;
  const asking = asksYou(row);

  return (
    <>
      <button
        type="button"
        className="deck-card-open"
        data-conversation-id={row.id}
        aria-current={props.current ? "true" : undefined}
        aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
        onClick={props.onOpen}
        onPointerEnter={() => actions.preload(row)}
        onFocus={() => actions.preload(row)}
        onKeyUp={(event) => {
          /* space would otherwise click the card */
          if (event.key === " ") {
            event.preventDefault();
          }
        }}
        onKeyDown={(event) => {
          if (isMenuKey(event)) {
            event.preventDefault();
            props.onMenuOpen();
            props.menu.show(null);
            return;
          }

          const card = event.currentTarget.closest("li");

          if (event.key === " " && card !== null) {
            event.preventDefault();
            props.onPeekKey(card);
            return;
          }

          const step = moveStep(event);

          if (step !== null) {
            event.preventDefault();
            props.onMove(step);
          }
        }}
      >
        <span className="deck-line deck-title-line">
          <span className="deck-title">{row.title}</span>
          {row.backgroundTasks !== undefined && status !== "working" && <BackgroundMark />}
          {props.remote !== null && <DeckMachineMark label={props.remote} />}
          {!asking && <StatusLabel status={status} progress={progress} />}
          <HarnessMark harness={row.harness} />
        </span>
        <span className="deck-line deck-meta">
          <DeckCardPlace row={row} branch={branch} />
          {props.away !== null && <AwayTag reason={props.away} />}
          {!asking && <DeckStatusExtras row={row} status={status} plan={plan} />}
          <DeckCardTime row={row} now={now} />
          {props.slot !== null && (
            <kbd className="deck-card-key" aria-hidden="true">
              {props.slot}
            </kbd>
          )}
        </span>
      </button>
      <DeckCardMenu
        title={row.title}
        conversationId={row.id}
        envKey={row.envKey}
        branch={branch?.branch ?? null}
        kept={row.keep === true}
        menu={props.menu}
        onShelve={props.onShelve}
        onOpen={props.onMenuOpen}
      />
      <DeckCardAsk
        row={row}
        status={<StatusLabel status={status} progress={progress} />}
        onOpen={props.onOpen}
      />
    </>
  );
}

export function DeckCard(props: DeckCardProps): ReactElement | null {
  const environments = useEnvironments();
  const session = sessionFor(environments, props.row.envKey);
  const menu = useDeckMenu();

  if (session === null) {
    return null;
  }

  return (
    <AppSessionContext.Provider value={session}>
      <li
        className="deck-card"
        data-current={props.current ? "true" : undefined}
        data-status={chatStatus(props.row)}
        data-slot-key={slotKey(props.row)}
        draggable
        onDragStart={props.onDragStart}
        onDragOver={props.onDragOver}
        onDrop={props.onDrop}
        onMouseEnter={(event) => props.onPeekEnter(event.currentTarget)}
        onMouseLeave={props.onPeekLeave}
        onContextMenu={(event) => {
          if ((event.target as Element).closest("input, textarea") !== null) {
            return;
          }

          event.preventDefault();
          props.onMenuOpen();
          menu.show({ x: event.clientX, y: event.clientY });
        }}
      >
        <CardBody {...props} menu={menu} />
      </li>
    </AppSessionContext.Provider>
  );
}
