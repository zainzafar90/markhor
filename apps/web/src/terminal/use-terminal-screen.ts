import { useCallback, useEffect, useRef, useState, type RefObject } from "react";

import type { ConnectionState } from "../api/stream-state.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { TerminalEnd } from "../contract/workspace/terminal-contract.ts";
import { deviceStorage } from "../settings/device-storage.ts";
import { useLatest } from "../ui/use-latest.ts";
import { GONE_END } from "./terminal-copy.ts";
import { waitForTerminalFont } from "./terminal-font.ts";
import { familyStore, terminalFamily } from "./terminal-font-family.ts";
import { createInputPump, type InputPump } from "./terminal-input-pump.ts";
import { modifiedText, type Mods } from "./terminal-keys.ts";
import { watchPinch } from "./terminal-pinch.ts";
import { loadFont, saveFont } from "./terminal-size.ts";
import { terminalSizeStore } from "./size/terminal-size-store.ts";
import type { TerminalScreen } from "./terminal-xterm.ts";
import type { LinkHandlers } from "./use-terminal-links.ts";

type ScreenState = {
  ready: boolean;
  link: ConnectionState;
  ended: TerminalEnd | null;
  notice: string | null;
};

type TerminalScreenHandle = {
  hostRef: RefObject<HTMLDivElement | null>;
  state: ScreenState;
  /* sticky modifiers apply to one typed key */
  sendText(text: string): void;
  /* pasted text: never modified */
  sendRaw(text: string): void;
};

type ScreenProps = {
  terminalId: string;
  screenRef: RefObject<TerminalScreen | null>;
  links: LinkHandlers;
  getMods(): Mods;
  onModsUsed(): void;
  onFind(): void;
  onGone(): void;
  onOff(): void;
};

/* one SIGWINCH per drag, not per frame */
const RESIZE_SETTLE_MS = 120;

const FIRST: ScreenState = { ready: false, link: "connected", ended: null, notice: null };

export function useTerminalScreen(props: ScreenProps): TerminalScreenHandle {
  const session = useAppSession();
  const sessionRef = useLatest(session);
  const { api } = session;
  const hostRef = useRef<HTMLDivElement>(null);
  const pumpRef = useRef<InputPump | null>(null);
  const sentSize = useRef("");
  const [state, setState] = useState<ScreenState>(FIRST);
  const latest = useLatest(props);
  const { terminalId, screenRef } = props;

  /* size set on attach, resize, pinch */
  const pushSize = useCallback(() => {
    const size = screenRef.current?.fit();

    if (!size || sentSize.current === `${size.cols}x${size.rows}`) {
      return;
    }

    sentSize.current = `${size.cols}x${size.rows}`;
    void api.resizeTerminal(terminalId, size).then((result) => {
      if (result.kind !== "ok") {
        sentSize.current = "";
      }
    });
  }, [screenRef, api, terminalId]);

  const sendRaw = useCallback((text: string) => {
    pumpRef.current?.write(new TextEncoder().encode(text));
  }, []);

  const sendText = useCallback(
    (text: string) => {
      sendRaw(modifiedText(text, latest.current.getMods()));
      latest.current.onModsUsed();
    },
    [sendRaw, latest],
  );

  useEffect(() => {
    const host = hostRef.current;
    let cancelled = false;
    let cleanup = (): void => undefined;

    if (host === null) {
      return;
    }

    const font = { size: loadFont(deviceStorage()) };
    const base = getComputedStyle(document.body).getPropertyValue("--font-terminal");
    const family = terminalFamily(familyStore.get(), base);

    void Promise.all([
      import("./terminal-xterm.ts"),
      waitForTerminalFont(document.fonts, `${font.size}px ${family}`),
    ]).then(([{ createScreen }]) => {
      if (cancelled) {
        return;
      }

      const screen = createScreen(host, {
        fontSize: font.size,
        fontFamily: family,
        links: (line) => latest.current.links.links(line),
        onLink: (link) => latest.current.links.open(link),
        onFindKey: () => latest.current.onFind(),
      });
      const pump = createInputPump({
        terminalId,
        send: (body) => api.sendTerminalInput(terminalId, body),
        onRefused: (notice) => setState((was) => ({ ...was, notice })),
      });
      const stop = api.streamTerminal(terminalId, {
        onWrite: (bytes) => screen.write(bytes),
        onReset: (bytes, dropped) => screen.reset(bytes, dropped),
        onEnded: (ended) => setState((was) => ({ ...was, ended })),
        onState: (link) => setState((was) => ({ ...was, link })),
        onGone: () => {
          setState((was) => ({ ...was, ended: GONE_END }));
          latest.current.onGone();
        },
        onOff: () => latest.current.onOff(),
        onUnauthorized: () => sessionRef.current.reportUnauthorized(),
        onFailed: (notice) => setState((was) => ({ ...was, notice })),
      });
      let settle = 0;
      const resize = new ResizeObserver(() => {
        window.clearTimeout(settle);
        settle = window.setTimeout(pushSize, RESIZE_SETTLE_MS);
      });
      const unpinch = watchPinch(
        host,
        () => font.size,
        (size) => {
          font.size = size;
          screen.setFont(size);
          pushSize();
        },
        (size) => {
          saveFont(deviceStorage(), size);
          terminalSizeStore.refresh();
        },
      );
      const unsize = terminalSizeStore.subscribe(() => {
        const size = terminalSizeStore.get();

        if (size !== font.size) {
          font.size = size;
          screen.setFont(size);
          pushSize();
        }
      });

      const unfamily = familyStore.subscribe(() => {
        screen.setFontFamily(terminalFamily(familyStore.get(), base));
        pushSize();
      });

      screenRef.current = screen;
      pumpRef.current = pump;
      screen.onData((text) => sendText(text));
      resize.observe(host);
      pushSize();
      setState((was) => ({ ...was, ready: true }));

      cleanup = () => {
        stop();
        resize.disconnect();
        window.clearTimeout(settle);
        unpinch();
        unfamily();
        unsize();
        pump.dispose();
        screen.dispose();
        screenRef.current = null;
        pumpRef.current = null;
      };
    });

    return () => {
      cancelled = true;
      cleanup();
    };
  }, [terminalId, api, sessionRef, screenRef, latest, pushSize, sendText]);

  return { hostRef, state, sendText, sendRaw };
}
