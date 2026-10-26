import { useQuery, type UseQueryResult } from "@tanstack/react-query";
import { useCallback, useEffect, useRef, useState } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { PreviewSlot } from "../contract/preview-contract.ts";
import { parseAddress } from "./preview-address.ts";
import { copyText, openFreshTab, popOutWindow } from "./preview-browser-tab.ts";
import { previewScanQuery, type PreviewScan } from "./preview-queries.ts";
import { usePreviewView, type PreviewView, type PreviewViewControls } from "./use-preview-view.ts";

export type PreviewPaneState = {
  scan: UseQueryResult<PreviewScan, Error>;
  controls: PreviewViewControls;
  /* the open preview's slot once its dev server is gone */
  gone: PreviewSlot | null;
  note: string | null;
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

/* a slot is gone when the server says stopped, or no longer lists it after this open */
function goneSlot(scan: PreviewScan | undefined, updatedAt: number, view: PreviewViewControls) {
  if (view.view.kind !== "open" || scan === undefined) {
    return null;
  }

  const shown = view.view;
  const listed = scan.slots.slots.find((each) => each.slot === shown.slot.slot);

  if (listed?.state === "stopped") {
    return listed;
  }

  return listed === undefined && updatedAt > shown.shown ? shown.slot : null;
}

export function usePreviewPane(
  conversationId: string,
  intent: string | null,
  onIntentUsed: () => void,
): PreviewPaneState {
  const session = useAppSession();
  const scan = useQuery(previewScanQuery(session, conversationId));
  const controls = usePreviewView(conversationId);
  const [said, setSaid] = useState<{ text: string; during: PreviewView } | null>(null);
  const dismissed = useRef(false);
  const { view, open, fail, reopen, close, freshTabUrl } = controls;
  const found = scan.data?.servers.servers ?? [];
  const soleServer =
    found.length === 1 && scan.data?.slots.slots.length === 0 ? found[0] : undefined;
  const solePort = soleServer?.port ?? null;

  /* a note belongs to the view it was said in, so it clears itself */
  const say = useCallback(
    (text: string | null) => setSaid(text === null ? null : { text, during: view }),
    [view],
  );

  const openServer = useCallback(
    (port: number) => {
      dismissed.current = false;
      open({ port, confirmed: false, path: "/" });
    },
    [open],
  );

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

      if (parsed.port === null) {
        reopen(parsed.path);
        return view.kind === "open" ? null : "Open a server first, then a path in it.";
      }

      dismissed.current = false;
      open({ port: parsed.port, confirmed: true, path: parsed.path });
      return null;
    },
    [open, reopen, view.kind],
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
    gone: goneSlot(scan.data, scan.dataUpdatedAt, controls),
    note: said !== null && said.during === view ? said.text : null,
    go,
    openServer,
    confirmPending() {
      if (view.kind === "confirm") {
        open({ port: view.port, confirmed: true, path: view.path });
      }
    },
    retry() {
      if (view.kind === "open") {
        open({ port: view.slot.upstream_port, confirmed: false, path: view.path });
      }
    },
    reload() {
      reopen(view.kind === "open" ? view.path : "/");
    },
    closePreview() {
      dismissed.current = true;
      close();
    },
    openInTab: () => void openFreshTab(freshTabUrl, say),
    popOut: () => void popOutWindow(freshTabUrl, say),
    copyAddress() {
      if (view.kind === "open") {
        void copyText(`http://localhost:${view.slot.upstream_port}${view.path}`, say);
      }
    },
  };
}
