import type { HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { StopStream } from "../api/stream-state.ts";
import type { TerminalApi, TerminalConnection } from "./terminal-api.ts";

const NO_STOP: StopStream = () => undefined;

/* keeps terminal client out of main bundle */
export function createLazyTerminalApi(call: HttpCall, connection: TerminalConnection): TerminalApi {
  let loading: Promise<TerminalApi> | null = null;

  function load(): Promise<TerminalApi> {
    loading ??= import("./terminal-api.ts")
      .then((module) => module.createHttpTerminalApi(call, connection))
      .catch((error: unknown) => {
        loading = null;
        console.error("markhor: terminal client failed to load", error);
        throw error;
      });

    return loading;
  }

  async function via<T>(run: (api: TerminalApi) => Promise<ApiResult<T>>): Promise<ApiResult<T>> {
    let api: TerminalApi;

    try {
      api = await load();
    } catch {
      return { kind: "unknown", reason: "network error: the terminal code did not load" };
    }

    return run(api);
  }

  return {
    getTerminalAccess: () => via((api) => api.getTerminalAccess()),
    setDeviceTerminal: (deviceId, body) => via((api) => api.setDeviceTerminal(deviceId, body)),
    getTerminalSettings: () => via((api) => api.getTerminalSettings()),
    setTerminalSettings: (body) => via((api) => api.setTerminalSettings(body)),
    listTerminals: (conversationId) => via((api) => api.listTerminals(conversationId)),
    openTerminal: (conversationId, body) => via((api) => api.openTerminal(conversationId, body)),
    openLoginTerminal: (body) => via((api) => api.openLoginTerminal(body)),
    openSignInTerminal: (agentId, body) => via((api) => api.openSignInTerminal(agentId, body)),
    resizeTerminal: (terminalId, body) => via((api) => api.resizeTerminal(terminalId, body)),
    closeTerminal: (terminalId) => via((api) => api.closeTerminal(terminalId)),
    sendTerminalInput: (terminalId, body) => via((api) => api.sendTerminalInput(terminalId, body)),
    streamTerminal(terminalId, handlers) {
      let stopped = false;
      let stop = NO_STOP;

      load().then(
        (api) => {
          if (!stopped) {
            stop = api.streamTerminal(terminalId, handlers);
          }
        },
        () => handlers.onFailed("The terminal code did not load. Reload the page."),
      );

      return () => {
        stopped = true;
        stop();
      };
    },
  };
}
