import type { ReactElement } from "react";

import type { Harness } from "../contract/agent/harness-contract.ts";
import { openAgentPicker } from "../handoff/handoff-open.ts";
import type { AgentRailSource } from "../handoff/use-agent-tabs.ts";
import { ModelPicker } from "../models/model-picker.tsx";
import type { ChatModel } from "../models/use-chat-model.ts";
import "../styles/composer-controls.css";
import type { ChatControls } from "./use-chat-controls.ts";

/* agent and model; effort lives in popover */
export function ComposerControls(props: {
  harness: Harness;
  chat: ChatModel;
  controls: ChatControls;
  lastRun: string | null;
  agent: ReactElement;
  agentRail: AgentRailSource;
  project?: string | null;
  desk?: boolean;
  modelBlocked?: string | null;
}): ReactElement {
  const { harness, chat, controls } = props;
  const desk = props.desk === true;

  return (
    <span className="composer-controls">
      {desk ? (
        <span className="model-chip">
          {props.agent}
          <ModelPicker
            harness={harness}
            chat={chat}
            effort={controls.effort}
            options={controls}
            lastRun={props.lastRun}
            agentRail={props.agentRail}
            project={props.project ?? null}
            blocked={props.modelBlocked ?? null}
            onSwitchAgent={openAgentPicker}
          />
        </span>
      ) : (
        <>
          {props.agent}
          <ModelPicker
            harness={harness}
            chat={chat}
            effort={controls.effort}
            options={controls}
            lastRun={props.lastRun}
            agentRail={props.agentRail}
            project={props.project ?? null}
            blocked={props.modelBlocked ?? null}
          />
        </>
      )}
    </span>
  );
}
