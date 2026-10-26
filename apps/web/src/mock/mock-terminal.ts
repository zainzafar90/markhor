import type { ApiResult } from "../api/zenro-api.ts";
import {
  MAX_PER_CHAT,
  type TerminalAccess,
  type TerminalEnd,
  type TerminalInfo,
} from "../contract/terminal-contract.ts";
import { decodeBase64 } from "../terminal/terminal-base64.ts";
import type { TerminalApi } from "../terminal/terminal-api.ts";
import type { TerminalStreamHandlers } from "../terminal/terminal-stream.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { MOCK_PROMPT, newMockShell, stepMockShell, type MockShell } from "./mock-terminal-shell.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

type MockTerminal = {
  info: TerminalInfo;
  shell: MockShell;
  history: string;
  expected: Map<string, number>;
  viewers: Set<TerminalStreamHandlers>;
};

type TerminalState = { terminals: Map<string, MockTerminal>; devices: TerminalAccess["devices"] };

const STATES = new WeakMap<MockJournal, TerminalState>();
const BANNER = `Zenro demo shell. Type help.\r\n${MOCK_PROMPT}`;

function state(journal: MockJournal): TerminalState {
  const found = STATES.get(journal) ?? {
    terminals: new Map(),
    devices: [
      { device_id: "demo-phone", name: "phone", enabled: false },
      { device_id: "demo-laptop", name: "laptop", enabled: true },
    ],
  };

  STATES.set(journal, found);
  return found;
}

function emit(terminal: MockTerminal, text: string): void {
  terminal.history += text;

  for (const viewer of terminal.viewers) {
    viewer.onWrite(new TextEncoder().encode(text));
  }
}

function endTerminal(terminal: MockTerminal, end: TerminalEnd): void {
  terminal.info = { ...terminal.info, ended: end };

  for (const viewer of terminal.viewers) {
    viewer.onEnded(end);
  }

  terminal.viewers.clear();
}

function mockTerminals(journal: MockJournal, chatId: string): MockTerminal[] {
  return [...state(journal).terminals.values()].filter(
    (terminal) => terminal.info.conversation_id === chatId,
  );
}

function open(
  journal: MockJournal,
  chatId: string,
  terminalId: string,
  cols: number,
  rows: number,
) {
  const known = state(journal).terminals.get(terminalId);

  if (known) {
    return ok(200, { environment_id: journal.environmentId, replayed: true, terminal: known.info });
  }

  const live = mockTerminals(journal, chatId).filter((one) => one.info.ended === null);

  if (live.length >= MAX_PER_CHAT) {
    return rejection(journal, "terminal_limit", `this chat already has ${MAX_PER_CHAT} terminals`);
  }

  const info: TerminalInfo = {
    terminal_id: terminalId,
    conversation_id: chatId,
    cols,
    rows,
    busy: false,
    started_at: new Date().toISOString(),
    ended: null,
  };
  const terminal: MockTerminal = {
    info,
    shell: newMockShell(),
    history: BANNER,
    expected: new Map(),
    viewers: new Set(),
  };

  state(journal).terminals.set(terminalId, terminal);

  return ok(201, { environment_id: journal.environmentId, replayed: false, terminal: info });
}

function input(
  journal: MockJournal,
  terminalId: string,
  clientId: string,
  seq: number,
  data: string,
) {
  const terminal = state(journal).terminals.get(terminalId);

  if (!terminal) {
    return rejection(journal, "not_found", "terminal not found");
  }

  const expected = terminal.expected.get(clientId) ?? 0;
  const reply = (applied: boolean, next: number) =>
    ok(200, { environment_id: journal.environmentId, applied, next_seq: next });

  if (seq !== expected || terminal.info.ended !== null) {
    return reply(false, expected);
  }

  terminal.expected.set(clientId, expected + 1);

  const step = stepMockShell(terminal.shell, new TextDecoder().decode(decodeBase64(data)));

  terminal.shell = step.shell;
  emit(terminal, step.output);

  if (step.exited) {
    endTerminal(terminal, { reason: "exited", exit_code: 0 });
  }

  return reply(true, expected + 1);
}

function close(journal: MockJournal, terminalId: string) {
  const terminal = state(journal).terminals.get(terminalId);

  if (!terminal) {
    return rejection(journal, "not_found", "terminal not found");
  }

  if (terminal.info.ended === null) {
    endTerminal(terminal, { reason: "closed", exit_code: null });
  }

  return ok(200, {
    environment_id: journal.environmentId,
    replayed: false,
    terminal: terminal.info,
  });
}

function stream(journal: MockJournal, terminalId: string, handlers: TerminalStreamHandlers) {
  const terminal = state(journal).terminals.get(terminalId);

  if (!terminal) {
    queueMicrotask(handlers.onGone);
    return () => undefined;
  }

  queueMicrotask(() => {
    handlers.onState("connected");
    handlers.onReset(new TextEncoder().encode(terminal.history), false);

    if (terminal.info.ended !== null) {
      handlers.onEnded(terminal.info.ended);
    } else {
      terminal.viewers.add(handlers);
    }
  });

  return () => void terminal.viewers.delete(handlers);
}

export function mockTerminalApi(journal: MockJournal, read: Run, write: Run): TerminalApi {
  const env = journal.environmentId;
  const access = (): TerminalAccess => ({
    environment_id: env,
    permission: "allowed",
    devices: state(journal).devices.map((device) => ({ ...device })),
  });

  return {
    getTerminalAccess: () => read(() => ok(200, access())),
    setDeviceTerminal: (deviceId, body) =>
      write(() => {
        const device = state(journal).devices.find((each) => each.device_id === deviceId);

        if (!device) {
          return rejection(journal, "not_found", "no such device");
        }

        device.enabled = body.enabled;
        return ok(200, access());
      }),
    listTerminals: (chatId) =>
      read(() =>
        ok(200, {
          environment_id: env,
          terminals: mockTerminals(journal, chatId).map((one) => ({ ...one.info })),
        }),
      ),
    openTerminal: (chatId, body) =>
      write(() => open(journal, chatId, body.terminal_id, body.cols, body.rows)),
    resizeTerminal: (terminalId, body) =>
      write(() => {
        const terminal = state(journal).terminals.get(terminalId);

        if (terminal) {
          terminal.info = { ...terminal.info, cols: body.cols, rows: body.rows };
        }

        return terminal
          ? ok(200, { environment_id: env })
          : rejection(journal, "not_found", "gone");
      }),
    closeTerminal: (terminalId) => write(() => close(journal, terminalId)),
    sendTerminalInput: (terminalId, body) =>
      write(() => input(journal, terminalId, body.client_id, body.seq, body.data)),
    streamTerminal: (terminalId, handlers) => stream(journal, terminalId, handlers),
  };
}
