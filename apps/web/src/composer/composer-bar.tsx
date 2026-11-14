import { useSyncExternalStore, type ReactElement } from "react";

import { useSyncSnapshot } from "../app/app-context.tsx";
import { modelSwitchBlock } from "../models/switch/model-switch-gate.ts";
import { acpAgentOf, canSteerWith } from "../steer/steer-gate.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { AGENT_SUPPORT } from "../controls/agent-controls.ts";
import { ComposerControls } from "../controls/composer-controls.tsx";
import { ModeChip } from "../controls/mode-chip.tsx";
import { PlanChip } from "../controls/plan-chip.tsx";
import type { ChatControls } from "../controls/use-chat-controls.ts";
import { HandoffAgentMenu } from "../handoff/handoff-agent-menu.tsx";
import type { ComposerHandoff } from "../handoff/use-composer-handoff.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import type { ChatModel } from "../models/use-chat-model.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import { useDrawerScope } from "../shell/use-shell-width.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { ComposerBarDesk } from "./composer-bar-desk.tsx";
import type { PromptHistory } from "./history/use-prompt-history.ts";
import type { ComposerStash } from "./stash/use-composer-stash.ts";
import type { ComposerSubmit } from "./composer-submit-state.ts";
import type { ComposerText } from "./use-composer-text.ts";

/* controls on the left, actions on the right */
export function ComposerBar(props: {
  store: TranscriptStore;
  conversationId: string;
  harness: Harness | null;
  defaultModel: string | null;
  workspace: ChatWorkspace;
  chat: ChatModel;
  controls: ChatControls;
  draft: ComposerText;
  history: PromptHistory;
  stash: ComposerStash;
  submit: ComposerSubmit;
  handoff: ComposerHandoff;
  running: boolean;
  onFiles(files: File[]): void;
  onNotice(message: string): void;
}): ReactElement {
  const { environment } = useSyncSnapshot();
  const desktop = useDrawerScope() === null;
  const { harness, stash } = props;
  const lastRun = useSyncExternalStore(props.store.blocks.subscribeAny, props.store.runClock.model);
  const acpAgent = props.workspace.summary?.acp_agent;
  const accountId = props.workspace.summary?.account_id;
  const { history, draft } = props;
  const canRecall = history.hasPrompts && (draft.text === "" || history.recalling);
  const recall = canRecall ? () => history.step("back", draft.restoreText) : null;
  const canSteer = canSteerWith(
    harness,
    environment?.steer_harnesses ?? [],
    acpAgentOf(acpAgent, environment?.acp_agents),
  );

  const agentRail =
    harness !== null && props.defaultModel !== null
      ? {
          current: {
            harness,
            ...(acpAgent === undefined ? {} : { acp_agent: acpAgent }),
            ...(accountId === undefined ? {} : { account: accountId }),
            model: props.defaultModel,
          },
          pendingFrom: props.workspace.summary?.pending_switch?.from ?? null,
          agentSwitch: props.handoff.agent,
          chat: { mode: props.controls.mode.shown, plan: props.controls.plan.shown },
        }
      : null;

  const planSupported = harness !== null && AGENT_SUPPORT[harness].plan;

  const controls =
    harness !== null && agentRail !== null ? (
      <ComposerControls
        harness={harness}
        chat={props.chat}
        controls={props.controls}
        lastRun={lastRun}
        desk
        modelBlocked={modelSwitchBlock(
          props.running,
          acpAgentOf(acpAgent, environment?.acp_agents),
        )}
        project={props.workspace.summary?.project_id ?? null}
        agentRail={agentRail}
        agent={<HandoffAgentMenu {...agentRail} />}
      />
    ) : (
      <span className="composer-controls">{harness && HARNESS_LABEL[harness]}</span>
    );

  return (
    <ComposerBarDesk
      conversationId={props.conversationId}
      workspace={props.workspace}
      mode={
        harness === null ? null : (
          <>
            <ModeChip harness={harness} mode={props.controls.mode} />
            {planSupported && <PlanChip plan={props.controls.plan} />}
          </>
        )
      }
      model={controls}
      plan={planSupported ? props.controls.plan : null}
      steerMode={canSteer ? props.submit.setting : null}
      draft={props.draft}
      stash={stash}
      submit={props.submit}
      running={props.running}
      micInBar={desktop}
      recall={desktop ? null : recall}
      onFiles={props.onFiles}
      onNotice={props.onNotice}
    />
  );
}
