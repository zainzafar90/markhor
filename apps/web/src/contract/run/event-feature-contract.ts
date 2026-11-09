import { readAccountEvent, type AccountEventBody } from "../agent/account-contract.ts";
import { readHandoffEvent, type HandoffEventBody } from "../transfer/handoff-event-contract.ts";
import {
  importEventType,
  readImportEvent,
  type ImportEventBody,
} from "../transfer/import-event-contract.ts";
import {
  readWaveFourEvent,
  waveFourEventType,
  type WaveFourEventBody,
} from "../git/pull-request-event-contract.ts";
import {
  readScheduleEvent,
  scheduleEventType,
  type ScheduleEventBody,
} from "../schedule/schedule-event-contract.ts";
import {
  readTransferEvent,
  transferEventType,
  type TransferEventBody,
} from "../transfer/transfer-event-contract.ts";
import {
  readRewindEvent,
  rewindEventType,
  type RewindEventBody,
} from "../transfer/rewind-event-contract.ts";

type FeatureEventBody =
  | ScheduleEventBody
  | AccountEventBody
  | ImportEventBody
  | RewindEventBody
  | HandoffEventBody
  | TransferEventBody
  | WaveFourEventBody;

export function readFeatureEvent(
  type: string,
  value: unknown,
  path: string,
): FeatureEventBody | undefined {
  const imported = importEventType(type);

  if (imported !== undefined) {
    return readImportEvent(imported, value, path);
  }

  const rewind = rewindEventType(type);

  if (rewind !== undefined) {
    return readRewindEvent(rewind, value, path);
  }

  if (type === "conversation.agent_switched" || type === "run.handoff") {
    return readHandoffEvent(type, value, path);
  }

  const transfer = transferEventType(type);

  if (transfer !== undefined) {
    return readTransferEvent(transfer, value, path);
  }

  const schedule = scheduleEventType(type);

  if (schedule !== undefined) {
    return readScheduleEvent(schedule, value, path);
  }

  if (type === "accounts.changed") {
    return readAccountEvent(type, value, path);
  }

  const waveFour = waveFourEventType(type);

  return waveFour === undefined ? undefined : readWaveFourEvent(waveFour, value, path);
}
