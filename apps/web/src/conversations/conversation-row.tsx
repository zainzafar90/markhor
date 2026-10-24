import { useEffect, useRef, useState, type ReactElement, type ReactNode } from "react";

import { TitleEditor } from "./title-editor.tsx";

type RowMode = "view" | "menu" | "edit";

export type ConversationRowProps = {
  id: string;
  title: string;
  current: boolean;
  /* null while the server has no such conversation */
  onRename: ((title: string) => Promise<string | null>) | null;
  onSelect(): void;
  onPreload(): void;
  onLeave(): void;
  children: ReactNode;
};

/* F2, double-click or the context menu rename */
export function ConversationRow(props: ConversationRowProps): ReactElement {
  const [mode, setMode] = useState<RowMode>("view");
  const returnFocus = useRef(false);
  const button = useRef<HTMLButtonElement>(null);
  const { onRename } = props;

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
        onDone={close}
      />
    );
  }

  return (
    <>
      <button
        ref={button}
        type="button"
        className="conversation-row"
        data-conversation-id={props.id}
        aria-current={props.current ? "page" : undefined}
        aria-keyshortcuts={onRename ? "F2" : undefined}
        onClick={props.onSelect}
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
          if (event.key === "F2" && onRename) {
            event.preventDefault();
            setMode("edit");
          }
        }}
        onContextMenu={(event) => {
          if (onRename) {
            event.preventDefault();
            setMode("menu");
          }
        }}
      >
        {props.children}
      </button>
      {mode === "menu" && (
        <div className="row-menu" role="menu" aria-label={`Actions for ${props.title}`}>
          <button
            type="button"
            role="menuitem"
            className="row-menu-item"
            autoFocus
            onClick={() => setMode("edit")}
            onKeyDown={(event) => {
              if (event.key === "Escape") {
                event.preventDefault();
                event.stopPropagation();
                close(true);
              }
            }}
            onBlur={() => setMode((current) => (current === "menu" ? "view" : current))}
          >
            Rename
          </button>
        </div>
      )}
    </>
  );
}
