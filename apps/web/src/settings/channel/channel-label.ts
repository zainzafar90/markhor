export type BuildChannel = "dev" | "nightly" | "stable";

export function buildChannel(version: string, isDev: boolean): BuildChannel {
  if (isDev) {
    return "dev";
  }

  return /-nightly(\.|$)/.test(version) ? "nightly" : "stable";
}

export function channelPillLabel(channel: BuildChannel): string | null {
  if (channel === "stable") {
    return null;
  }

  return channel === "dev" ? "Dev" : "Nightly";
}
