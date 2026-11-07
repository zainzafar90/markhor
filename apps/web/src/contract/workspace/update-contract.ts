import { fail, readExact, readTag } from "../contract-reader.ts";

export type UpdateRelease =
  | { kind: "source_build" }
  | { kind: "unchecked" }
  | { kind: "up_to_date"; latest: string; checked_at_unix: number }
  | { kind: "available"; latest: string; notes_url: string; checked_at_unix: number }
  | { kind: "check_failed"; checked_at_unix: number };

export type UpdateInstall =
  | { kind: "idle" }
  | { kind: "downloading"; target: string }
  | { kind: "restarting"; target: string }
  | { kind: "failed"; message: string }
  | { kind: "updated"; version: string };

/* current is null for a source build */
export type UpdateStatus = {
  current: string | null;
  release: UpdateRelease;
  install: UpdateInstall;
  can_install: boolean;
};

/* rendered as a link: http(s) only */
function readLink(url: string, path: string): string {
  return /^https?:\/\//.test(url) ? url : fail(path, "expected an http(s) link");
}

function readRelease(value: unknown, path: string): UpdateRelease {
  const kind = readTag(value, path, "kind");

  switch (kind) {
    case "source_build":
    case "unchecked":
      readExact(value, path, ["kind"]);
      return { kind };
    case "up_to_date": {
      const release = readExact(value, path, ["kind", "latest", "checked_at_unix"]);

      return {
        kind,
        latest: release.str("latest"),
        checked_at_unix: release.uint("checked_at_unix"),
      };
    }
    case "available": {
      const keys = ["kind", "latest", "notes_url", "checked_at_unix"];
      const release = readExact(value, path, keys);

      return {
        kind,
        latest: release.str("latest"),
        notes_url: readLink(release.str("notes_url"), `${path}.notes_url`),
        checked_at_unix: release.uint("checked_at_unix"),
      };
    }
    case "check_failed":
      return {
        kind,
        checked_at_unix: readExact(value, path, ["kind", "checked_at_unix"]).uint(
          "checked_at_unix",
        ),
      };
    default:
      return fail(`${path}.kind`, `unknown release kind ${kind}`);
  }
}

function readInstall(value: unknown, path: string): UpdateInstall {
  const kind = readTag(value, path, "kind");

  switch (kind) {
    case "idle":
      readExact(value, path, ["kind"]);
      return { kind };
    case "downloading":
    case "restarting":
      return { kind, target: readExact(value, path, ["kind", "target"]).str("target") };
    case "failed":
      return { kind, message: readExact(value, path, ["kind", "message"]).str("message") };
    case "updated":
      return { kind, version: readExact(value, path, ["kind", "version"]).str("version") };
    default:
      return fail(`${path}.kind`, `unknown install kind ${kind}`);
  }
}

export function readUpdateStatus(value: unknown): UpdateStatus {
  const status = readExact(value, "update", ["current", "release", "install", "can_install"]);

  return {
    current: status.nullableStr("current"),
    release: readRelease(status.raw("release"), "update.release"),
    install: readInstall(status.raw("install"), "update.install"),
    can_install: status.bool("can_install"),
  };
}
