import type { TerminalAccess } from "../contract/workspace/terminal-contract.ts";
import type { TerminalApi } from "../terminal/terminal-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { close, input, mockTerminals, open, state, stream } from "./mock-terminal-ops.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

/* the server's nil sign-in chat id */
const SIGN_IN_CHAT = "00000000-0000-0000-0000-000000000000";

export function mockTerminalApi(journal: MockJournal, read: Run, write: Run): TerminalApi {
  const env = journal.environmentId;
  const access = (): TerminalAccess => ({
    environment_id: env,
    permission: "allowed",
    devices: state(journal).devices.map((device) => ({ ...device })),
  });

  let idleHours = 12;

  return {
    getTerminalSettings: () => read(() => ok(200, { environment_id: env, idle_hours: idleHours })),
    setTerminalSettings: (body) =>
      write(() => {
        idleHours = body.idle_hours;
        return ok(200, { environment_id: env, idle_hours: idleHours });
      }),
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
    openLoginTerminal: (body) =>
      write(() => open(journal, SIGN_IN_CHAT, body.terminal_id, body.cols, body.rows)),
    openSignInTerminal: (_agent, body) =>
      write(() => open(journal, SIGN_IN_CHAT, body.terminal_id, body.cols, body.rows)),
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
