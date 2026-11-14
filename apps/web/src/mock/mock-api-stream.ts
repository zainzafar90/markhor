import type { StreamHandlers } from "../api/markhor-api.ts";
import type { BackgroundTasksUpdate } from "../contract/conversation/background-tasks-contract.ts";
import type { ToolOutputFrame } from "../contract/run/tool-output-contract.ts";
import type { MockServer } from "./mock-server.ts";

type StreamControl = { onNetwork(): void; onRestore(): void };

export type MockNetworkMode = "online" | "offline" | "drop_before_commit" | "drop_after_commit";

export type MockNetwork = { latencyMs: number; mode: MockNetworkMode };

export function createMockStreams(server: MockServer, network: () => MockNetwork) {
  const streams = new Set<StreamControl>();

  function streamEvents(after: number, handlers: StreamHandlers): () => void {
    let cursor = after;
    let connected = false;
    let stopped = false;
    let scheduled = false;

    function flush(): void {
      scheduled = false;

      for (const event of server.journal.events.slice(cursor)) {
        if (!connected || stopped) {
          return;
        }

        cursor += 1;
        handlers.onEvent(event);
      }
    }

    function schedule(): void {
      if (!scheduled) {
        scheduled = true;
        setTimeout(flush, network().latencyMs);
      }
    }

    function sync(): void {
      connected = network().mode !== "offline";
      handlers.onConnection(connected ? "connected" : "offline");
      schedule();
    }

    const control: StreamControl = {
      onNetwork: () => setTimeout(() => !stopped && sync(), network().latencyMs),
      onRestore: () => {
        stop();
        handlers.onResync("journal generation changed");
      },
    };

    function live(frame: ToolOutputFrame): void {
      if (connected && !stopped) {
        handlers.onToolOutput?.({ ...frame, replace: false });
      }
    }

    function background(update: BackgroundTasksUpdate): void {
      if (connected && !stopped) {
        handlers.onBackgroundTasks?.(update);
      }
    }

    function stop(): void {
      stopped = true;
      streams.delete(control);
      server.journal.listeners.delete(schedule);
      server.journal.live.delete(live);
      server.journal.background.delete(background);
    }

    streams.add(control);
    server.journal.listeners.add(schedule);
    server.journal.live.add(live);
    server.journal.background.add(background);
    control.onNetwork();

    return stop;
  }

  return { streams, streamEvents };
}
