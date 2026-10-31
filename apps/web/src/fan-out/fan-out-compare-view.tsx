import type { ReactElement } from "react";

import { AppSessionContext } from "../app/app-context.tsx";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { PaneHeader } from "../shell/pane-header.tsx";
import { FanOutColumn } from "./fan-out-column.tsx";
import { FanOutKeepDialog } from "./fan-out-keep-dialog.tsx";
import { useCompareGroup, type CompareLoad } from "./use-compare-group.ts";
import { useFanOutKeep } from "./use-fan-out-keep.ts";
import type { AppSession } from "../app/app-session.ts";
import "../styles/fan-out-compare.css";
import "../styles/usage-summary.css";

function Note(props: { text: string; alert?: boolean }): ReactElement {
  return (
    <p className="view-note" role={props.alert ? "alert" : undefined}>
      {props.text}
    </p>
  );
}

function Columns(props: {
  session: AppSession;
  load: Extract<CompareLoad, { kind: "ready" }>;
  onOpenChat(id: string): void;
}): ReactElement {
  const { group, chats } = props.load;
  const keep = useFanOutKeep(props.session, group.group_id, props.onOpenChat);

  return (
    <>
      <div className="fan-out-columns" role="list">
        {group.members.map((member, index) => (
          <div key={member.command_id} role="listitem" className="fan-out-page">
            <FanOutColumn
              member={member}
              chat={chats.get(member.conversation_id) ?? null}
              startedAt={group.created_at}
              position={`${index + 1} of ${group.members.length}`}
              onOpen={props.onOpenChat}
              onKeep={keep.ask}
            />
          </div>
        ))}
      </div>
      <FanOutKeepDialog keep={keep} others={group.members.length - 1} />
    </>
  );
}

function Body(props: {
  session: AppSession;
  load: CompareLoad;
  onOpenChat(id: string): void;
}): ReactElement {
  const { load } = props;

  switch (load.kind) {
    case "loading": {
      return <Note text="Loading the comparison…" />;
    }
    case "failed": {
      return (
        <>
          <Note text={`The comparison didn't load: ${load.message}`} alert />
          <button type="button" className="button small" onClick={load.retry}>
            Try again
          </button>
        </>
      );
    }
    case "closed": {
      return (
        <Note text="This comparison is finished. Its chats are in the sidebar or the archive." />
      );
    }
    case "ready": {
      return <Columns session={props.session} load={load} onOpenChat={props.onOpenChat} />;
    }
  }
}

function Loaded(props: {
  session: AppSession;
  groupId: string;
  onOpenDrawer: (() => void) | null;
  onOpenChat(id: string): void;
}): ReactElement {
  const load = useCompareGroup(props.session, props.groupId);
  const title = load.kind === "ready" ? load.group.title : "Compare";

  return (
    <AppSessionContext.Provider value={props.session}>
      <PaneHeader title={`Compare · ${title}`} onOpenDrawer={props.onOpenDrawer} />
      <div className="fan-out-view">
        <Body session={props.session} load={load} onOpenChat={props.onOpenChat} />
      </div>
    </AppSessionContext.Provider>
  );
}

export function FanOutCompareView(props: {
  envKey: string;
  groupId: string;
  onOpenDrawer: (() => void) | null;
  onOpenChat(id: string): void;
}): ReactElement {
  const session = sessionFor(useEnvironments(), props.envKey);

  if (!session) {
    return (
      <>
        <PaneHeader title="Compare" onOpenDrawer={props.onOpenDrawer} />
        <div className="fan-out-view">
          <Note text="That server isn't paired in this browser." alert />
        </div>
      </>
    );
  }

  return <Loaded {...props} session={session} />;
}
