import { Suspense, useState, type ReactElement } from "react";

import { AppSessionContext, useAppSession } from "../app/app-context.tsx";
import { ConnectionNotice } from "../connection/connection-status.tsx";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { FileLinksProvider } from "../file-links/file-links-provider.tsx";
import { TurnDiffLinkProvider } from "../git/turn-diff-link.tsx";
import { PreviewOpenerContext } from "../preview/preview-opener.ts";
import { continueChatFor } from "../rewind/handoff/continue-chat-for.ts";
import { ContinueChatContext } from "../rewind/handoff/continue-chat-context.ts";
import { BrokenSends } from "../send/broken-sends.tsx";
import { OpenInTerminalContext, terminalHandoff } from "../terminal/terminal-handoff.ts";
import { ConversationPane } from "./conversation-pane.tsx";
import { PromptLinkNotice } from "./prompt-link/prompt-link-notice.tsx";
import { CanvasOpenerContext } from "../agent-canvas/pane/canvas-opener-context.ts";
import { PagePlayerContext } from "../agent-pages/page-player-context.ts";
import { usePagePlayerState } from "../agent-pages/use-page-player.ts";
import { RightPane } from "./pane-chunks.ts";
import { PaneSheetFallback } from "./sheet/pane-sheet-fallback.tsx";
import { SideChatColumn } from "./side-chat/side-chat-column.tsx";
import type { MainContentProps } from "./main-content-props.ts";
import { OtherView } from "./main-other-view.tsx";

export type { MainContentProps } from "./main-content-props.ts";

/* the open chat runs against its own environment */
export function MainContent(props: MainContentProps): ReactElement {
  const environments = useEnvironments();
  const current = useAppSession();
  const { view, selected, workspace } = props;
  const [address, setAddress] = useState<string | null>(null);
  const player = usePagePlayerState(selected ?? "", {
    open: () => props.panel.openTab("page"),
    close: props.panel.close,
  });

  if (view.kind !== "chat") {
    return <OtherView {...props} view={view} />;
  }

  const openAddress = (next: string): void => {
    setAddress(next);
    props.panel.openTab("preview");
  };

  const session = (workspace && sessionFor(environments, workspace.envKey)) ?? current;
  const paneProps =
    selected !== null && workspace && props.panel.pane !== "closed"
      ? {
          pane: props.panel.pane,
          conversationId: selected,
          workspace,
          onSearchProject: props.onSearchProject,
          onOpenTab: props.panel.openTab,
          address,
          onOpenAddress: openAddress,
          onAddressUsed: () => setAddress(null),
          onCloseTab: props.panel.closeTab,
          onClose: props.panel.close,
          inert: props.inert,
        }
      : null;
  const body = (
    <>
      <SideChatColumn
        selected={selected}
        index={props.index}
        creations={props.creator.creations}
        fallbackEnv={current.environment.key}
        inert={props.inert}
      >
        <main className="main" inert={props.inert}>
          <ConnectionNotice />
          <BrokenSends />
          <PromptLinkNotice />
          <ConversationPane
            conversationId={selected}
            workspace={workspace}
            creation={selected === null ? undefined : props.creator.creations.get(selected)}
            lookupDone={props.allChatsAnswered}
            panelOpen={props.panel.pane !== "closed"}
            onTogglePanel={props.panel.togglePanel}
            onOpenSession={() => {
              if (props.panel.pane !== "panel") {
                props.panel.togglePanel();
              }
            }}
            onOpenTab={props.panel.openTab}
            onRetryCreate={props.creator.retry}
            onOpenView={props.onOpenView}
            onCreate={props.onCreate}
            onAddProject={props.onAddProject}
            onOpenDrawer={props.onOpenDrawer}
            onSearchProject={props.onSearchProject}
            onOpenProject={props.onOpenProject}
            onOpenChat={props.onOpen}
          />
        </main>
      </SideChatColumn>
      {paneProps && (
        <Suspense fallback={<PaneSheetFallback {...paneProps} />}>
          <RightPane {...paneProps} />
        </Suspense>
      )}
    </>
  );

  return (
    <AppSessionContext.Provider value={session}>
      {selected !== null && workspace ? (
        <FileLinksProvider envKey={workspace.envKey} conversationId={selected}>
          <TurnDiffLinkProvider
            conversationId={selected}
            onOpenDiff={() => props.panel.openTab("diff")}
          >
            <OpenInTerminalContext
              value={(code) => {
                terminalHandoff.queue(selected, code, Date.now());
                props.panel.openTab("terminal");
              }}
            >
              <PreviewOpenerContext.Provider value={openAddress}>
                <PagePlayerContext value={player}>
                  <CanvasOpenerContext value={() => props.panel.openTab("canvas")}>
                    <ContinueChatContext
                      value={continueChatFor(workspace, props.creator, props.onOpen)}
                    >
                      {body}
                    </ContinueChatContext>
                  </CanvasOpenerContext>
                </PagePlayerContext>
              </PreviewOpenerContext.Provider>
            </OpenInTerminalContext>
          </TurnDiffLinkProvider>
        </FileLinksProvider>
      ) : (
        body
      )}
    </AppSessionContext.Provider>
  );
}
