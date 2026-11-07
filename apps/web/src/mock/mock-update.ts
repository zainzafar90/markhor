import type { ApiResult } from "../api/markhor-api.ts";
import type {
  UpdateInstall,
  UpdateRelease,
  UpdateStatus,
} from "../contract/workspace/update-contract.ts";
import type { UpdateApi } from "../update/update-api.ts";
import type { MockDevicesOptions } from "./mock-devices.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

const CURRENT = "v0.1.0-719-g47275f2d";
const LATEST = "v0.1.0-742-g9c1d2e3f";
const NOTES = `https://github.com/zainzafar90/markhor-releases/releases/tag/${LATEST}`;
const STEP_MS = 1_500;
const RESTART_MS = 8_000;

/* ?update=available|busy|source|failed; else up to date */
type MockUpdateCase = "available" | "busy" | "source" | "failed" | "current";

function mockCase(): MockUpdateCase {
  const value = new URLSearchParams(globalThis.location?.search ?? "").get("update");
  const cases: readonly MockUpdateCase[] = ["available", "busy", "source", "failed"];

  return cases.find((known) => known === value) ?? "current";
}

function startRelease(chosen: MockUpdateCase, checkedAt: number): UpdateRelease {
  if (chosen === "source") {
    return { kind: "source_build" };
  }

  if (chosen === "current") {
    return { kind: "up_to_date", latest: CURRENT, checked_at_unix: checkedAt };
  }

  return { kind: "available", latest: LATEST, notes_url: NOTES, checked_at_unix: checkedAt };
}

export function mockUpdateApi(
  journal: MockJournal,
  read: Run,
  write: Run,
  devices: MockDevicesOptions,
): UpdateApi {
  const chosen = mockCase();
  let release = startRelease(chosen, Math.floor(Date.now() / 1_000) - 3_600);
  let install: UpdateInstall =
    chosen === "failed"
      ? {
          kind: "failed",
          message: "Could not download the update. Check the connection and try again",
        }
      : { kind: "idle" };
  let current: string | null = chosen === "source" ? null : CURRENT;

  const status = (): ApiResult<UpdateStatus> =>
    ok(200, {
      current,
      release,
      install,
      can_install:
        devices.owner &&
        release.kind === "available" &&
        install.kind !== "downloading" &&
        install.kind !== "restarting",
    });

  function finish(): void {
    install = { kind: "restarting", target: LATEST };
    setTimeout(() => {
      current = LATEST;
      release = {
        kind: "up_to_date",
        latest: LATEST,
        checked_at_unix: Math.floor(Date.now() / 1_000),
      };
      install = { kind: "updated", version: LATEST };
    }, RESTART_MS);
  }

  return {
    getUpdate: () => read(status),
    checkUpdate: () => read(status),
    installUpdate: () =>
      write(() => {
        if (!devices.owner) {
          return rejection(journal, "owner_only", "only an owner device may update Markhor");
        }

        if (chosen === "busy") {
          return rejection(
            journal,
            "run_active",
            "2 chats are still running. Let them finish or stop them, then update",
          );
        }

        install = { kind: "downloading", target: LATEST };
        setTimeout(finish, STEP_MS);

        return status();
      }),
  };
}
