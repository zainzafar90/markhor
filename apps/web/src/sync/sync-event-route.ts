import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import type { EnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { liveOutput } from "../transcript/tool/live-output.ts";

export type EventHooks = {
  onCommandAccepted(commandId: string): void;
  /* null after reconnect, when anything may change */
  onConversationsChanged(event: MarkhorEvent | null): void;
};

const DELTA_TYPES = new Set<MarkhorEvent["type"]>([
  "run.text",
  "run.reasoning",
  "run.usage",
  "run.tool_call",
  "run.tool_result",
]);

export function belongsToJournal(
  event: MarkhorEvent,
  environment: EnvironmentInfo | null,
): boolean {
  return (
    environment !== null &&
    event.environment_id === environment.environment_id &&
    event.journal_generation === environment.journal_generation
  );
}

export function routeEvent(
  event: MarkhorEvent,
  stores: ReadonlyMap<string, TranscriptStore>,
  hooks: EventHooks,
): void {
  if (event.conversation_id !== null) {
    stores.get(event.conversation_id)?.applyEvent(event);
  }

  if (event.type === "run.tool_result" && event.run_id !== null) {
    liveOutput.clearTool(event.run_id, event.data.tool_id);
  }

  if (event.type === "run.ended" && event.run_id !== null) {
    liveOutput.clearRun(event.run_id);
  }

  if (event.type === "command.accepted") {
    hooks.onCommandAccepted(event.data.command_id);
  }

  if (!DELTA_TYPES.has(event.type)) {
    hooks.onConversationsChanged(event);
  }
}
