import { readBlock } from "../run/block-contract.ts";
import { readRewound } from "./rewind-event-contract.ts";
import { readSwitchAgentReply, readSwitchAgentRequest } from "./handoff-contract.ts";
import { readHandoffPreview } from "./handoff-preview-contract.ts";

export const HANDOFF_READERS: Record<string, (value: unknown) => unknown> = {
  "rewound-with-agent.json": (value) => readRewound(value, "rewound"),
  "switch-agent-request.json": readSwitchAgentRequest,
  "switch-agent-request-fresh.json": readSwitchAgentRequest,
  "switch-agent-request-expected.json": readSwitchAgentRequest,
  "reply-switch-agent.json": readSwitchAgentReply,
  "reply-handoff-preview.json": readHandoffPreview,
  "reply-handoff-preview-refused.json": readHandoffPreview,
  "block-agent-switch.json": (value) => readBlock(value, "block"),
  "block-agent-switch-no-brief.json": (value) => readBlock(value, "block"),
  "block-agent-switch-mode-note.json": (value) => readBlock(value, "block"),
};

const AGENT_OPTIONAL = ["acp_agent", "mode_note"];

const REQUEST_OPTIONAL = ["acp_agent", "model", "effort", "expected_agent"];

export const HANDOFF_OPTIONAL: Record<string, readonly string[]> = {
  "rewound-with-agent.json": ["agent", ...AGENT_OPTIONAL],
  "switch-agent-request.json": REQUEST_OPTIONAL,
  "switch-agent-request-fresh.json": REQUEST_OPTIONAL,
  "switch-agent-request-expected.json": REQUEST_OPTIONAL,
  "reply-switch-agent.json": AGENT_OPTIONAL,
  "reply-handoff-preview.json": AGENT_OPTIONAL,
  "reply-handoff-preview-refused.json": AGENT_OPTIONAL,
  "block-agent-switch.json": AGENT_OPTIONAL,
  "block-agent-switch-no-brief.json": AGENT_OPTIONAL,
  "block-agent-switch-mode-note.json": AGENT_OPTIONAL,
  "event-conversation-agent-switched.json": AGENT_OPTIONAL,
  "event-run-handoff.json": AGENT_OPTIONAL,
};
