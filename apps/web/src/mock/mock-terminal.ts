import type { ApiResult } from "../api/zenro-api.ts";
import type { TerminalAccess } from "../contract/terminal-contract.ts";
import type { TerminalApi } from "../terminal/terminal-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { close, input, mockTerminals, open, state, stream } from "./mock-terminal-ops.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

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
