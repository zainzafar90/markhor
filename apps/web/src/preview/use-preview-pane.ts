import { useQuery, type UseQueryResult } from "@tanstack/react-query";
import { useCallback, useEffect, useRef, useState } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { PreviewSlot } from "../contract/workspace/preview-contract.ts";
import { parseAddress } from "./preview-address.ts";
import { copyAddress, openFreshTab, popOutWindow } from "./preview-browser-tab.ts";
import { previewScanQuery } from "./preview-queries.ts";
import { goneSlot } from "./preview-gone-slot.ts";
import { createScanPace, type PreviewScan } from "./preview-scan-pace.ts";
import { usePreviewNav } from "./use-preview-nav.ts";
import { usePreviewView, type OpenRequest, type PreviewViewControls } from "./use-preview-view.ts";
import type { PreviewView } from "./preview-view.ts";

export type PreviewPaneState = {
  scan: UseQueryResult<PreviewScan, Error>;
  controls: PreviewViewControls;
  gone: PreviewSlot | null;
  note: string | null;
  canBack: boolean;
  canForward: boolean;
  back(): void;
  forward(): void;
  frameLoaded(): void;
  go(address: string): string | null;
  openServer(port: number): void;
  confirmPending(): void;
  retry(): void;
  reload(): void;
  closePreview(): void;
  openInTab(): void;
  popOut(): void;
  copyAddress(): void;
};

export function usePreviewPane(
  conversationId: string,
  intent: string | null,
  onIntentUsed: () => void,
  hidden: boolean,
): PreviewPaneState {
  const session = useAppSession();
  const [pace] = useState(createScanPace);
  const scan = useQuery(previewScanQuery(session, conversationId, pace, !hidden));
  const controls = usePreviewView(conversationId);
  const [said, setSaid] = useState<{ text: string; during: PreviewView } | null>(null);
  const dismissed = useRef(false);
  const { view, fail, close, freshTabUrl, open: openView, reopen: reopenView } = controls;
  const { refetch } = scan;
  const open = useCallback(
    (request: OpenRequest) => {
      pace.reset();
      void refetch();
      openView(request);
    },
    [pace, refetch, openView],
  );
  const reopen = useCallback(
    (path: string) => {
      pace.reset();
      void refetch();
      reopenView(path);
    },
    [pace, refetch, reopenView],
  );
  const found = scan.data?.servers.servers ?? [];
  const soleServer =
    found.length === 1 && scan.data?.slots.slots.length === 0 ? found[0] : undefined;
  const solePort = soleServer?.port ?? null;

  const say = useCallback(
    (text: string | null) => setSaid(text === null ? null : { text, during: view }),
    [view],
  );

  const openPort = view.kind === "open" ? view.slot.upstream_port : null;

  const undismiss = useCallback(() => {
    dismissed.current = false;
  }, []);
  const gone = goneSlot(scan.data?.slots.slots, scan.dataUpdatedAt, controls.view);
  const nav = usePreviewNav(gone === null ? openPort : null, undismiss, open, reopen);
  const { visit, follow, forget } = nav;
  const { noteLocation } = controls;
  const current = useRef(view);

  useEffect(() => {
    current.current = view;
  }, [view]);

  /* a load happened: ask once where, no polling */
  const frameLoaded = useCallback(() => {
    const asked = current.current;

    if (asked.kind !== "open") {
      return;
    }

    void session.api.previewLocation(conversationId, asked.slot.slot).then((located) => {
      if (located.kind !== "ok" || located.value.path === null || current.current !== asked) {
        return;
      }

      noteLocation(located.value.path);
      follow({ port: asked.slot.upstream_port, path: located.value.path });
    });
  }, [conversationId, session, follow, noteLocation]);

  const openServer = useCallback((port: number) => visit({ port, path: "/" }, false), [visit]);

  const go = useCallback(
    (address: string): string | null => {
      const parsed = parseAddress(address);

      if (parsed.kind === "invalid") {
        return parsed.reason;
      }

      if (parsed.kind === "external") {
        window.open(parsed.url, "_blank", "noopener,noreferrer");
        return null;
      }

      const port = parsed.port ?? openPort;

      if (port === null) {
        return "Open a server first, then a path in it.";
      }

      visit({ port, path: parsed.path }, true);
      return null;
    },
    [openPort, visit],
  );

  useEffect(() => {
    if (view.kind === "idle" && solePort !== null && !dismissed.current) {
      openServer(solePort);
    }
  }, [view.kind, solePort, openServer]);

  useEffect(() => {
    if (intent === null) {
      return;
    }

    const reason = go(intent);

    if (reason !== null) {
      fail(reason);
    }

    onIntentUsed();
  }, [intent, go, fail, onIntentUsed]);

  return {
    scan,
    controls,
    gone,
    note: said !== null && said.during === view ? said.text : null,
    canBack: nav.canBack,
    canForward: nav.canForward,
    back: nav.back,
    forward: nav.forward,
    frameLoaded,
    go,
    openServer,
    confirmPending() {
      if (view.kind === "confirm") {
        open({ port: view.port, confirmed: true, path: view.path });
      }
    },
    retry() {
      if (view.kind === "open") {
        open({ port: view.slot.upstream_port, confirmed: false, path: view.path, fresh: true });
      }
    },
    reload() {
      if (view.kind === "open" && gone !== null) {
        open({ port: view.slot.upstream_port, confirmed: false, path: view.path, fresh: true });
      } else {
        reopen(view.kind === "open" ? view.path : "/");
      }
    },
    closePreview() {
      dismissed.current = true;
      forget();
      close();
    },
    openInTab: () => void openFreshTab(freshTabUrl, say),
    popOut: () => void popOutWindow(freshTabUrl, say),
    copyAddress() {
      if (view.kind === "open") {
        void copyAddress(`http://localhost:${view.slot.upstream_port}${view.path}`, say);
      }
    },
  };
}
