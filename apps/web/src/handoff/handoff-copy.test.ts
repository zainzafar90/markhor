import assert from "node:assert/strict";
import { test } from "node:test";

import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import { agentName } from "./handoff-agent-label.ts";
import { dividerText } from "./handoff-divider-text.ts";
import { formatTokens } from "./handoff-format.ts";

const FACTS = {
  agent: "codex",
  model: "gpt-5.5",
  switch_kind: "switched",
  brief_tokens: 11_200,
  brief_blob_id: "01920000-0000-7000-8000-00000000d101",
  mode_note: "Ask (no plan mode on Codex)",
} as const;

const HERMES: AcpAgent = { id: "hermes", label: "Hermes" };

test("token counts read as one decimal of thousands, so 11200 shows as 11.2k", () => {
  assert.equal(formatTokens(11_200), "11.2k");
  assert.equal(formatTokens(11_249), "11.2k");
  assert.equal(formatTokens(16_000), "16k");
  assert.equal(formatTokens(1_000), "1k");
});

test("small token counts stay whole numbers, since a k would round them to nothing", () => {
  assert.equal(formatTokens(0), "0");
  assert.equal(formatTokens(842), "842");
  assert.equal(formatTokens(999), "999");
});

test("millions get their own unit so the chip stays short", () => {
  assert.equal(formatTokens(1_250_000), "1.3M");
});

test("an ACP agent is named by its configured label, falling back to its id", () => {
  const hermes = { harness: "acp", acp_agent: "hermes" } as const;

  assert.equal(agentName(hermes, [HERMES]), "Hermes");
  assert.equal(agentName(hermes, []), "hermes");
  assert.equal(agentName({ harness: "acp" }, []), "ACP agent");
});

test("Claude reads as the short name the divider uses, other agents as in the picker", () => {
  assert.equal(agentName({ harness: "claude" }, []), "Claude");
  assert.equal(agentName({ harness: "codex" }, []), "Codex");
});

test("a switch divider names the agent and model, the brief size, and the mode note", () => {
  assert.deepEqual(dividerText(FACTS, []), {
    title: "Switched to Codex · gpt-5.5",
    brief: { label: "brief 11.2k tokens", blobId: FACTS.brief_blob_id },
    note: "Ask (no plan mode on Codex)",
  });
});

test("a fresh session divider says so and has no brief row when none was sent", () => {
  const text = dividerText(
    {
      agent: "claude",
      model: "opus",
      switch_kind: "fresh",
      brief_tokens: null,
      brief_blob_id: null,
    },
    [],
  );

  assert.deepEqual(text, { title: "Fresh session · Claude · opus", brief: null, note: null });
});

test("a session lost on return reads as started fresh, not as a switch", () => {
  const text = dividerText({ ...FACTS, switch_kind: "started_fresh" }, []);

  assert.equal(text.title, "Started fresh · Codex · gpt-5.5");
});

test("a brief with no stored text shows its size but offers nothing to open", () => {
  const text = dividerText({ ...FACTS, brief_blob_id: null }, []);

  assert.deepEqual(text.brief, { label: "brief 11.2k tokens", blobId: null });
});
