import type { ReactElement } from "react";

import { LightboxProvider } from "../../lightbox/chat/lightbox-provider.tsx";
import { PanelClose } from "../../shell/panel-close.tsx";
import { PanelTabStrip } from "../../shell/panel-tabs.tsx";
import { useCanvasItems, useChatStore } from "../layout/use-canvas-items.ts";
import { CanvasSurface } from "./canvas-surface.tsx";
import "./canvas.css";

/* a view of shown items; stores nothing */
export function CanvasPane(props: { conversationId: string }): ReactElement {
  const { conversationId } = props;
  const store = useChatStore(conversationId);
  const items = useCanvasItems(store, conversationId);

  return (
    <aside className="diff-pane canvas-pane" aria-label="Canvas">
      <header className="session-panel-head">
        <PanelTabStrip />
        <PanelClose />
      </header>
      <LightboxProvider store={store}>
        {items.length === 0 ? (
          <p className="canvas-empty">Pages and images the agent shows appear here.</p>
        ) : (
          <CanvasSurface conversationId={conversationId} items={items} />
        )}
      </LightboxProvider>
    </aside>
  );
}
