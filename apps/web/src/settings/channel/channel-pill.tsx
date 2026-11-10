import type { ReactElement } from "react";

import { buildChannel, channelPillLabel } from "./channel-label.ts";

const label = channelPillLabel(buildChannel(MARKHOR_VERSION, import.meta.env.DEV));

export function ChannelPill(): ReactElement | null {
  return label === null ? null : <span className="badge badge-amber">{label}</span>;
}
