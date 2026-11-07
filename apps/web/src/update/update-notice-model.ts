import type { UpdateStatus } from "../contract/workspace/update-contract.ts";

export const INSTALL_COMMAND = "curl -fsSL https://markhor.cc/install | sh";

export type NoticeView =
  | { kind: "available"; version: string; notesUrl: string; canInstall: boolean; marker: string }
  | { kind: "downloading"; version: string }
  | { kind: "restarting"; version: string }
  | { kind: "failed"; message: string; canRetry: boolean; marker: string }
  | { kind: "updated"; version: string; marker: string };

/* the commit hash means nothing to a reader */
export function displayVersion(tag: string): string {
  return tag.replace(/-g[0-9a-f]+$/, "");
}

/* marker: what Later or OK hides */
function shownView(status: UpdateStatus): NoticeView | null {
  const { install, release } = status;

  switch (install.kind) {
    case "downloading":
      return { kind: "downloading", version: displayVersion(install.target) };
    case "restarting":
      return { kind: "restarting", version: displayVersion(install.target) };
    case "failed":
      return {
        kind: "failed",
        message: install.message,
        canRetry: status.can_install,
        marker: `failed:${install.message}`,
      };
    case "updated":
      return {
        kind: "updated",
        version: displayVersion(install.version),
        marker: `updated:${install.version}`,
      };
    case "idle":
      break;
  }

  if (release.kind !== "available") {
    return null;
  }

  return {
    kind: "available",
    version: displayVersion(release.latest),
    notesUrl: release.notes_url,
    canInstall: status.can_install,
    marker: `later:${release.latest}`,
  };
}

export function noticeView(
  status: UpdateStatus | undefined,
  dismissed: string | null,
): NoticeView | null {
  if (status === undefined) {
    return null;
  }

  const view = shownView(status);

  if (view === null || ("marker" in view && view.marker === dismissed)) {
    return null;
  }

  return view;
}

export function isInstalling(status: UpdateStatus | undefined): boolean {
  const kind = status?.install.kind;

  return kind === "downloading" || kind === "restarting";
}

/* About row: version, then release state */
export function versionNote(status: UpdateStatus | undefined, failed: boolean): string {
  if (status === undefined) {
    return failed ? "Could not read the version" : "Loading…";
  }

  const { release } = status;

  if (status.current === null || release.kind === "source_build") {
    return "Built from source; update it from source";
  }

  const current = displayVersion(status.current);

  switch (release.kind) {
    case "unchecked":
      return `${current} · not checked yet`;
    case "up_to_date":
      return `${current} · up to date`;
    case "available":
      return `${current} · ${displayVersion(release.latest)} is out`;
    case "check_failed":
      return `${current} · could not check for updates`;
  }
}
