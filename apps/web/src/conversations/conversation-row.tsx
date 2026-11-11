import { useEffect, useRef, useState, type ReactElement, type ReactNode } from "react";

import { writeChatDrag } from "../composer/chat/chat-drag.ts";
import { DotsIcon } from "../art/icon.tsx";
import { withMenuIcons } from "../art/menu-icons.tsx";
import { Menu, type MenuItem } from "../ui/menu.tsx";
import { useLongPress } from "../ui/use-long-press.ts";
import {
  dropChat,
  endChatMove,
  leaveChat,
  moveByKey,
  overChat,
  startChatMove,
  type ChatMove,
} from "../sidebar/chat-order/chat-row-drag.ts";
import type { ChatNeighbours } from "../sidebar/chat-order/sidebar-chat-order.ts";
import type { DropPlace } from "../sidebar/sidebar-sort.ts";
import { TitleEditor } from "./title-editor.tsx";

type RowMode = "view" | "menu" | "edit";

type ConversationRowProps = {
  id: string;
  title: string;
  hint: string;
  current: boolean;
  /* null while the server has no such conversation */
  onRename: ((title: string) => Promise<string | null>) | null;
  onArchive: (() => void) | null;
  /* pin and snooze, between rename and archive */
  marks: readonly MenuItem[];
  onSelect(): void;
  /* null: not selectable yet */
  onToggleSelect: (() => void) | null;
  selected: boolean;
  /* any chat is selected, so a click toggles */
  selecting: boolean;
  /* undefined: not in a movable run */
  near: ChatNeighbours | undefined;
  onMove(id: string, target: string, place: DropPlace): void;
  onPreload(): void;
  onLeave(): void;
  children: ReactNode;
};

/* F2, double-click or the menu rename */
export function ConversationRow(props: ConversationRowProps): ReactElement {
  const [mode, setMode] = useState<RowMode>("view");
  const returnFocus = useRef(false);
  const button = useRef<HTMLButtonElement>(null);
  const { onRename, onArchive, near } = props;
  const hold = useLongPress(() => setMode("menu"));

  useEffect(() => {
    if (mode === "view" && returnFocus.current) {
      returnFocus.current = false;
      button.current?.focus();
    }
  }, [mode]);

  function close(refocus: boolean): void {
    returnFocus.current = refocus;
    setMode("view");
  }

  if (mode === "edit" && onRename) {
    return (
      <TitleEditor
        className="row-editor"
        initial={props.title}
        label="Conversation title"
        onSave={onRename}
        onDone={(refocus) => {
          returnFocus.current = refocus;
          setMode("view");
        }}
      />
    );
  }

  const items: MenuItem[] = [
    ...(onRename
      ? [{ id: "rename", label: "Rename", hint: "F2", run: () => setMode("edit") }]
      : []),
    ...props.marks,
    ...(onArchive ? [{ id: "archive", label: "Archive", run: onArchive }] : []),
  ];

  return (
    <>
      <button
        ref={button}
        type="button"
        className="conversation-row"
        data-conversation-id={props.id}
        title={props.hint}
        aria-current={props.current ? "page" : undefined}
        data-selected={props.selected ? "true" : undefined}
        aria-keyshortcuts={onRename ? "F2" : undefined}
        {...hold}
        draggable
        onDragStart={(event) => {
          writeChatDrag(event.dataTransfer, props.id, props.title);

          if (near) {
            startChatMove(event, props.id, near.scope);
          }
        }}
        onDragEnd={endChatMove}
        onDragOver={near ? (event) => overChat(event, near.scope) : undefined}
        onDragLeave={leaveChat}
        onDrop={near ? (event) => dropChat(event, props.id, near.scope, props.onMove) : undefined}
        onClick={(event) => {
          const toggle = props.onToggleSelect;

          if (toggle && (event.metaKey || event.ctrlKey || props.selecting)) {
            toggle();
          } else {
            props.onSelect();
          }
        }}
        onDoubleClick={() => {
          if (onRename) {
            setMode("edit");
          }
        }}
        onPointerEnter={props.onPreload}
        onPointerLeave={props.onLeave}
        onFocus={props.onPreload}
        onBlur={props.onLeave}
        onKeyDown={(event) => {
          const move: ChatMove = (target, place) => props.onMove(props.id, target, place);

          if (moveByKey(event, props.near, move)) {
            return;
          }

          if (event.key === "F2" && onRename) {
            event.preventDefault();
            setMode("edit");
          }
        }}
        onContextMenu={(event) => {
          if (items.length > 0) {
            event.preventDefault();
            setMode("menu");
          }
        }}
      >
        {props.children}
      </button>
      {items.length > 0 && (
        <button
          type="button"
          className="row-more icon-button"
          aria-label={`More for ${props.title}`}
          aria-haspopup="menu"
          aria-expanded={mode === "menu"}
          onClick={() => setMode("menu")}
        >
          <DotsIcon size={16} />
        </button>
      )}
      {mode === "menu" && (
        <Menu
          label={`Actions for ${props.title}`}
          items={withMenuIcons(items)}
          anchor={button}
          onClose={close}
        />
      )}
    </>
  );
}
