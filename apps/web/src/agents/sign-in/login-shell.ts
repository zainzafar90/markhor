import { describeServerFailure } from "../../api/markhor-api.ts";
import { uuidV7 } from "../../api/uuid-v7.ts";
import { createInputPump, type InputPump } from "../../terminal/terminal-input-pump.ts";
import type { TerminalApi } from "../../terminal/terminal-api.ts";

const FIRST_SIZE = { cols: 80, rows: 24 };

type LoginApi = Pick<TerminalApi, "openLoginTerminal" | "sendTerminalInput" | "closeTerminal">;

export type LoginStart =
  | { kind: "opened"; id: string; refused: string | null }
  | { kind: "failed"; problem: string }
  | { kind: "ignored" }
  | { kind: "abandoned" };

export type LoginShell = {
  start(command: string): Promise<LoginStart>;
  /* the problem, or null */
  close(): Promise<string | null>;
  /* the server already ended it */
  forget(): void;
  dispose(): void;
};

/* one sign-in shell, closed on dispose */
export function createLoginShell(api: LoginApi): LoginShell {
  let active: string | null = null;
  let opening = false;
  let disposed = false;
  let pump: InputPump | null = null;

  async function close(): Promise<string | null> {
    const open = active;

    active = null;
    pump?.dispose();
    pump = null;

    if (open === null) {
      return null;
    }

    const closed = await api.closeTerminal(open);

    return closed.kind === "ok" ? null : describeServerFailure(closed);
  }

  async function type(id: string, command: string): Promise<string | null> {
    let refused: string | null = null;
    const typing = createInputPump({
      send: (body) => api.sendTerminalInput(id, body),
      onRefused: (message) => {
        refused = message;
      },
    });

    pump = typing;
    typing.write(new TextEncoder().encode(`${command}\r`));
    await typing.idle();
    typing.dispose();

    return refused;
  }

  async function start(command: string): Promise<LoginStart> {
    if (active !== null || opening) {
      return { kind: "ignored" };
    }

    opening = true;

    const opened = await api.openLoginTerminal({
      terminal_id: uuidV7(),
      ...FIRST_SIZE,
    });

    opening = false;

    if (opened.kind !== "ok") {
      return { kind: "failed", problem: describeServerFailure(opened) };
    }

    const id = opened.value.terminal.terminal_id;

    if (disposed) {
      await api.closeTerminal(id);
      return { kind: "abandoned" };
    }

    active = id;

    const refused = await type(id, command);

    return disposed ? { kind: "abandoned" } : { kind: "opened", id, refused };
  }

  return {
    start,
    close,
    forget: () => {
      active = null;
    },
    dispose: () => {
      disposed = true;
      void close().then((problem) => {
        if (problem !== null) {
          console.warn("markhor: sign-in terminal not closed", problem);
        }
      });
    },
  };
}
