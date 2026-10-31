import { useQuery, useQueryClient, type UseQueryResult } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import { uuidV7 } from "../api/uuid-v7.ts";
import { describeFailure } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { TerminalAccess, TerminalInfo } from "../contract/workspace/terminal-contract.ts";
import { GONE_END, openRefusal } from "./terminal-copy.ts";
import {
  terminalAccessKey,
  terminalAccessQuery,
  terminalListKey,
  terminalListQuery,
} from "./terminal-queries.ts";

const FIRST_SIZE = { cols: 80, rows: 24 };

export type TerminalTabs = {
  access: UseQueryResult<TerminalAccess>;
  list: UseQueryResult<TerminalInfo[]>;
  tabs: readonly TerminalInfo[];
  activeId: string | null;
  notice: string | null;
  opening: boolean;
  select(terminalId: string): void;
  open(): void;
  /* fresh server state, so a busy shell is not missed */
  isBusy(terminalId: string): Promise<boolean>;
  close(terminalId: string): void;
  markGone(info: TerminalInfo): void;
  refreshAccess(): void;
};

/* a terminal the server forgot stays as an ended tab until closed */
function withGone(live: readonly TerminalInfo[], gone: Record<string, TerminalInfo>) {
  const known = new Set(live.map((each) => each.terminal_id));

  return [...live, ...Object.values(gone).filter((each) => !known.has(each.terminal_id))];
}

export function useTerminalTabs(conversationId: string): TerminalTabs {
  const session = useAppSession();
  const client = useQueryClient();
  const envKey = session.environment.key;
  const access = useQuery(terminalAccessQuery(session));
  const list = useQuery({
    ...terminalListQuery(session, conversationId),
    enabled: access.data?.permission === "allowed",
  });
  const [chosen, setChosen] = useState<string | null>(null);
  const [gone, setGone] = useState<Record<string, TerminalInfo>>({});
  const [notice, setNotice] = useState<string | null>(null);
  const [opening, setOpening] = useState(false);
  const tabs = withGone(list.data ?? [], gone);
  const activeId = tabs.some((each) => each.terminal_id === chosen)
    ? chosen
    : (tabs[0]?.terminal_id ?? null);
  const listKey = terminalListKey(envKey, conversationId);

  const refreshAccess = useCallback(() => {
    void client.invalidateQueries({ queryKey: terminalAccessKey(envKey), exact: true });
  }, [client, envKey]);

  async function open(): Promise<void> {
    const body = { terminal_id: uuidV7(), ...FIRST_SIZE };

    setOpening(true);
    setNotice(null);

    const result = await session.api.openTerminal(conversationId, body);

    setOpening(false);

    if (result.kind !== "ok") {
      setNotice(
        result.kind === "rejected"
          ? openRefusal(result.error.error, result.error.message)
          : describeFailure(result),
      );

      if (result.kind === "rejected" && result.error.error === "terminal_off") {
        refreshAccess();
      }

      return;
    }

    setChosen(result.value.terminal.terminal_id);
    await client.invalidateQueries({ queryKey: listKey, exact: true });
  }

  async function isBusy(terminalId: string): Promise<boolean> {
    const fresh = await list.refetch();

    return fresh.data?.find((each) => each.terminal_id === terminalId)?.busy ?? false;
  }

  async function close(terminalId: string): Promise<void> {
    if (gone[terminalId]) {
      setGone(({ [terminalId]: _removed, ...rest }) => rest);
      return;
    }

    const result = await session.api.closeTerminal(terminalId);

    if (result.kind !== "ok") {
      setNotice(describeFailure(result));
    }

    await client.invalidateQueries({ queryKey: listKey, exact: true });
  }

  return {
    access,
    list,
    tabs,
    activeId,
    notice,
    opening,
    select: setChosen,
    open: () => void open(),
    isBusy,
    close: (terminalId) => void close(terminalId),
    markGone: (info) =>
      setGone((was) => ({ ...was, [info.terminal_id]: { ...info, ended: GONE_END } })),
    refreshAccess,
  };
}
