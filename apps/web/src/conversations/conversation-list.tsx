import { useVirtualizer } from "@tanstack/react-virtual";
import { useRef, type ReactElement } from "react";

import { CRACKED_GARDEN, StateArt, ZEN_GARDEN } from "../art/state-art.tsx";
import type { ChatsLoad } from "../shell/use-workspace-index.ts";
import { showsChatsHeading } from "./sidebar-chats-heading.ts";
import { SidebarItemView } from "./sidebar-item-view.tsx";
import type { SidebarItem } from "./sidebar-items.ts";
import { virtualizeItems } from "./conversation-list-model.ts";
import "../styles/sidebar-agent-child.css";

export { VIRTUALIZE_AFTER } from "./conversation-list-model.ts";

const ESTIMATE: Record<SidebarItem["kind"], number> = {
  heading: 30,
  project: 34,
  section: 34,
  row: 62,
  group: 46,
  settled: 30,
  snoozed: 30,
  "more-projects": 30,
  unreachable: 40,
  elsewhere: 30,
};

function itemClass(item: SidebarItem): string {
  if (item.kind === "row") {
    const base = item.nested ? "conversation-item nested" : "conversation-item";

    const grouped = item.inGroup ? `${base} in-group` : base;

    return item.agentChild?.under ? `${grouped} agent-child` : grouped;
  }

  return `sidebar-line sidebar-line-${item.kind}`;
}

function VirtualItems(props: { items: readonly SidebarItem[] }): ReactElement {
  const list = useRef<HTMLUListElement>(null);
  const virtualizer = useVirtualizer({
    count: props.items.length,
    getScrollElement: () => list.current,
    estimateSize: (index) => ESTIMATE[props.items[index]?.kind ?? "row"],
    getItemKey: (index) => props.items[index]?.key ?? index,
    overscan: 12,
  });

  return (
    <ul ref={list} className="conversation-list" data-virtual="true">
      <li
        className="virtual-spacer"
        style={{ height: virtualizer.getTotalSize() }}
        aria-hidden="true"
      />
      {virtualizer.getVirtualItems().map((virtual) => {
        const item = props.items[virtual.index];

        return item ? (
          <li
            key={item.key}
            data-index={virtual.index}
            ref={virtualizer.measureElement}
            className={`${itemClass(item)} virtual-item`}
            style={{ transform: `translateY(${virtual.start}px)` }}
          >
            <SidebarItemView item={item} />
          </li>
        ) : null;
      })}
    </ul>
  );
}

export function ChatsState(props: { load: ChatsLoad; empty: boolean }): ReactElement | null {
  if (props.load.kind === "pending") {
    return <p className="sidebar-note">Loading chats…</p>;
  }

  if (props.load.kind === "failed") {
    const { retry } = props.load;

    return (
      <StateArt art={CRACKED_GARDEN} className="sidebar-state" role="alert">
        <p>Chats didn't load: {props.load.message}</p>
        <button type="button" className="button small" onClick={retry}>
          Try again
        </button>
      </StateArt>
    );
  }

  return props.empty ? (
    <StateArt art={ZEN_GARDEN} className="sidebar-state">
      <p>Nothing here yet. Start a chat.</p>
    </StateArt>
  ) : null;
}

function shown(item: SidebarItem, load: ChatsLoad, empty: boolean): boolean {
  return (
    item.kind !== "heading" ||
    item.section !== "chats" ||
    showsChatsHeading({ count: item.count, load: load.kind, empty })
  );
}

export function ConversationList(props: {
  items: readonly SidebarItem[];
  load: ChatsLoad;
}): ReactElement {
  const empty = !props.items.some((item) => item.kind === "row");
  const noProjects = !props.items.some((item) => item.kind === "project");
  const items = props.items.filter((item) => shown(item, props.load, empty));

  if (virtualizeItems(items.length)) {
    return <VirtualItems items={items} />;
  }

  return (
    <ul className="conversation-list">
      {items.map((item) => (
        <li key={item.key} className={itemClass(item)}>
          <SidebarItemView item={item} />
          {item.kind === "heading" && item.section === "chats" && (
            <ChatsState load={props.load} empty={empty} />
          )}
          {item.kind === "heading" && item.section === "projects" && noProjects && (
            <p className="sidebar-note">No projects yet. Add a folder with +.</p>
          )}
        </li>
      ))}
    </ul>
  );
}
