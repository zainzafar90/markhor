import { useLayoutEffect, useRef, useState, type ReactElement } from "react";

import { sideChat } from "../../shell/side-chat/side-chat-store.ts";
import { AppSessionContext } from "../../app/app-context.tsx";
import { useChatContext } from "../../context/use-chat-context.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { HarnessMark } from "../../harness/harness-mark.tsx";
import { HARNESS_LABEL } from "../../harness/harness-choice.ts";
import { chatStatus } from "../../status/chat-status.ts";
import { StatusLabel } from "../../status/status-ring.tsx";
import { todoSummary } from "../../todo/todo-model.ts";
import { TodoUnavailable } from "../../todo/todo-unavailable.tsx";
import { useTodoLoad } from "../../todo/use-todo-list.ts";
import { DeckPeekBody } from "./deck-peek-body.tsx";
import { peekTop } from "./deck-peek-model.ts";
import { DeckProjectIcon } from "../card/deck-project-icon.tsx";
import { useDeckDecision } from "../card/use-deck-ask.ts";
import { usePeekData } from "./use-deck-peek-data.ts";
import type { DeckPeekControls, PeekAnchor } from "./use-deck-peek.ts";
import { usePeekKeys } from "./use-peek-keys.ts";
import "./deck-peek.css";

type PeekActions = { onOpen(): void; onShelve(): void };

function Meta(props: { row: ChatRow; machine: string }): ReactElement {
  const { meter } = useChatContext(props.row.id, true);
  const agent =
    props.row.harness === null ? null : (props.row.acpAgent ?? HARNESS_LABEL[props.row.harness]);

  return (
    <p className="peek-meta">
      <HarnessMark harness={props.row.harness} />
      {agent !== null && <span>{agent}</span>}
      <span>{props.machine}</span>
      {meter.kind === "filled" && <span className="tabular">{meter.percent}% context</span>}
    </p>
  );
}

function Footer(): ReactElement {
  return (
    <footer className="peek-footer">
      <span>
        <kbd>⌘O</kbd> open
      </span>
      <span>
        <kbd>⌘\</kbd> beside
      </span>
      <span>
        <kbd>⌘E</kbd> shelve
      </span>
      <span>
        <kbd>Esc</kbd> close
      </span>
    </footer>
  );
}

function PeekCard(props: {
  row: ChatRow;
  machine: string;
  anchor: PeekAnchor;
  focusIn: boolean;
  controls: DeckPeekControls;
  actions: PeekActions;
}): ReactElement {
  const { row, controls } = props;
  const root = useRef<HTMLElement>(null);
  const [top, setTop] = useState(props.anchor.top);
  const { data } = usePeekData(row);
  const { state: decision, decide } = useDeckDecision(
    row,
    data?.ask?.kind === "approval" ? data.ask.approvalId : "",
  );
  const plan = useTodoLoad(row.id);
  const summary = todoSummary(plan.items);
  const waiting = data?.ask?.kind === "approval" && data.decidable;

  useLayoutEffect(() => {
    const node = root.current;

    if (node === null) {
      return;
    }

    const place = (): void =>
      setTop(peekTop(props.anchor.top, window.innerHeight, node.offsetHeight));
    const observer = new ResizeObserver(place);

    place();
    observer.observe(node);

    return () => observer.disconnect();
  }, [props.anchor.top]);

  useLayoutEffect(() => {
    if (props.focusIn) {
      root.current?.focus();
    }
  }, [props.focusIn]);

  usePeekKeys(root, controls.card, {
    onOpen: props.actions.onOpen,
    onBeside: () => {
      sideChat.open(null, row.id);
      controls.close();
    },
    onShelve: props.actions.onShelve,
    onClose: controls.close,
    onYes: waiting ? () => decide("allow") : null,
    onNo: waiting ? () => decide("deny") : null,
  });

  return (
    <section
      ref={root}
      className="deck-peek"
      role="dialog"
      aria-label={`Peek: ${row.title}`}
      tabIndex={-1}
      style={{ top, left: props.anchor.left }}
      onMouseEnter={() => controls.enter(row.id)}
      onMouseLeave={controls.leave}
      onFocusCapture={() => controls.retain({ focused: true })}
      onBlurCapture={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          controls.retain({ focused: false });
        }
      }}
    >
      <header className="peek-head">
        <DeckProjectIcon projectId={row.projectId} name={row.projectName} />
        <h2 className="peek-title">{row.title}</h2>
        <StatusLabel
          status={chatStatus(row)}
          progress={summary.total === 0 ? null : summary.done / summary.total}
        />
      </header>
      <Meta row={row} machine={props.machine} />
      {plan.failed && <TodoUnavailable />}
      <DeckPeekBody
        conversationId={row.id}
        data={data ?? null}
        decision={decision}
        onYes={() => decide("allow")}
        onNo={() => decide("deny")}
        onDraftChange={(draft) => controls.retain({ draft })}
      />
      <Footer />
    </section>
  );
}

export function DeckPeek(props: {
  row: ChatRow | null;
  controls: DeckPeekControls;
  actions: PeekActions;
}): ReactElement | null {
  const environments = useEnvironments();
  const { row, controls } = props;
  const session = row === null ? null : sessionFor(environments, row.envKey);
  const { state, anchor } = controls;

  if (row === null || session === null || anchor === null || state.kind !== "open") {
    return null;
  }

  return (
    <AppSessionContext.Provider value={session}>
      <PeekCard
        key={row.id}
        row={row}
        machine={session.environment.label}
        anchor={anchor}
        focusIn={state.via === "key"}
        controls={controls}
        actions={props.actions}
      />
    </AppSessionContext.Provider>
  );
}
