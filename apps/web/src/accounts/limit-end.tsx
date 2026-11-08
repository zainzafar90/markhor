import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useSyncExternalStore, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { AgentCliList } from "../contract/agent/agent-cli-contract.ts";
import type { Block } from "../contract/run/block-contract.ts";
import { useConversations } from "../conversations/use-conversations.ts";
import { useAgentSwitch } from "../handoff/use-agent-switch.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { agentsQuery } from "../agents/agents-queries.ts";
import { usageLimitsQuery } from "../usage/usage-queries.ts";
import { cachedSignIn, limitEndView } from "./account-limits-model.ts";
import { useAccounts } from "./use-accounts.ts";
import "../styles/accounts.css";

type RunStatus = Extract<Block, { kind: "run_status" }>;

function LimitEndBody(props: { store: TranscriptStore; block: RunStatus }): ReactElement | null {
  const { store, block } = props;
  const session = useAppSession();
  const chats = useConversations();
  const isLast = useSyncExternalStore(
    store.blocks.subscribeAny,
    () => store.blocks.order().at(-1) === block.block_id,
  );
  const accounts = useAccounts(isLast);
  const limits = useQuery({ ...usageLimitsQuery(session), enabled: isLast });
  const cachedAgents = useQueryClient().getQueryData<AgentCliList>(agentsQuery(session).queryKey);
  const chat = chats.data?.find((each) => each.conversation_id === store.conversationId);
  const agentSwitch = useAgentSwitch(store, chat ?? null);

  if (!isLast || chat === undefined) {
    return null;
  }

  const view = limitEndView({
    reason: block.reason,
    chat: {
      harness: chat.harness,
      ...(block.account === undefined ? {} : { account: block.account }),
    },
    accounts,
    limits: limits.data,
    nativeSignIn: cachedSignIn(cachedAgents, chat.harness),
  });

  if (view === null) {
    return null;
  }

  return (
    <div className="limit-end" role="status">
      <span className="limit-end-head">{view.head}</span>
      {view.options.map((option) => (
        <button
          key={option.account ?? "default"}
          type="button"
          className="button small"
          disabled={agentSwitch.reason !== null || agentSwitch.working}
          title={agentSwitch.reason ?? undefined}
          onClick={() =>
            agentSwitch.choose({
              harness: chat.harness,
              ...(option.account === undefined ? {} : { account: option.account }),
              fresh: false,
            })
          }
        >
          {option.text}
        </button>
      ))}
      {agentSwitch.failure !== null && (
        <span className="message-error" role="alert">
          {agentSwitch.failure}
        </span>
      )}
    </div>
  );
}

/* cheap check first; most rows aren't limit ends */
export function LimitEnd(props: { store: TranscriptStore; block: RunStatus }): ReactElement | null {
  const { reason } = props.block;

  if (reason !== "usage_limit" && reason !== "rate_limit") {
    return null;
  }

  return <LimitEndBody store={props.store} block={props.block} />;
}
