import {
  lazy,
  Suspense,
  useEffect,
  useState,
  useSyncExternalStore,
  type ReactElement,
} from "react";

import { ConversationSidebar } from "../conversations/conversation-sidebar.tsx";
import { useConversationCreator } from "../conversations/use-conversation-creator.ts";
import { useConversations } from "../conversations/use-conversations.ts";
import { useSelectedConversation } from "../conversations/use-selected-conversation.ts";
import type { MockApi } from "../mock/mock-api.ts";
import { BrokenSends } from "../send/broken-sends.tsx";
import { ConversationPane } from "./conversation-pane.tsx";

/* dev builds only; production drops these chunks */
const MockControls = import.meta.env.DEV
  ? lazy(() =>
      import("../mock/mock-controls.tsx").then((module) => ({ default: module.MockControls })),
    )
  : null;
const PerfPanel = import.meta.env.DEV
  ? lazy(() => import("../perf/perf-panel.tsx").then((module) => ({ default: module.PerfPanel })))
  : null;

const PHONE_QUERY = "(max-width: 640px)";

function useIsPhone(): boolean {
  return useSyncExternalStore(
    (listener) => {
      const query = window.matchMedia(PHONE_QUERY);
      query.addEventListener("change", listener);
      return () => query.removeEventListener("change", listener);
    },
    () => window.matchMedia(PHONE_QUERY).matches,
  );
}

export function AppShell(props: { mock: MockApi | null; perf: boolean }): ReactElement {
  const [selected, select] = useSelectedConversation();
  const creator = useConversationCreator();
  const conversations = useConversations();
  const isPhone = useIsPhone();
  const [drawerOpen, setDrawerOpen] = useState(false);
  const firstConversation = conversations.data?.[0]?.conversation_id;

  useEffect(() => {
    if (selected === null && firstConversation) {
      select(firstConversation);
    }
  }, [firstConversation, select, selected]);

  useEffect(() => {
    if (!drawerOpen) {
      return;
    }

    const close = (event: KeyboardEvent): void => {
      if (event.key === "Escape") {
        setDrawerOpen(false);
      }
    };

    window.addEventListener("keydown", close);
    return () => window.removeEventListener("keydown", close);
  }, [drawerOpen]);

  function open(id: string): void {
    select(id);
    setDrawerOpen(false);
  }

  return (
    <div className="app" data-drawer={drawerOpen ? "open" : "closed"}>
      <div className="sidebar-wrap" inert={isPhone && !drawerOpen}>
        <ConversationSidebar
          selected={selected}
          creations={creator.creations}
          onSelect={open}
          onCreate={() => open(creator.create(null))}
        />
      </div>
      {isPhone && drawerOpen && (
        <button
          type="button"
          className="drawer-backdrop"
          aria-label="Close conversations"
          onClick={() => setDrawerOpen(false)}
        />
      )}
      <main className="main" inert={isPhone && drawerOpen}>
        <BrokenSends />
        <ConversationPane
          conversationId={selected}
          creation={selected === null ? undefined : creator.creations.get(selected)}
          onRetryCreate={creator.retry}
          onCreate={() => open(creator.create(null))}
          onOpenDrawer={isPhone ? () => setDrawerOpen(true) : null}
        />
      </main>
      <Suspense fallback={null}>
        {MockControls && props.mock && <MockControls mock={props.mock} />}
        {PerfPanel && props.perf && <PerfPanel />}
      </Suspense>
    </div>
  );
}
