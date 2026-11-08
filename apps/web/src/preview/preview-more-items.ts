import type { PreviewServer } from "../contract/workspace/preview-contract.ts";
import type { MenuItem } from "../ui/menu.tsx";
import { serverText } from "./preview-outcome.ts";

const ORDER = ["full", "tablet", "phone"] as const;

export type PreviewWidth = (typeof ORDER)[number];

export const WIDTHS: Record<PreviewWidth, number | null> = { full: null, tablet: 820, phone: 390 };

const LABELS: Record<PreviewWidth, string> = {
  full: "Full width",
  tablet: "Tablet width",
  phone: "Phone width",
};

export type PreviewMoreProps = {
  servers: readonly PreviewServer[];
  openPort: number | null;
  width: PreviewWidth;
  phone: boolean;
  canPopOut: boolean;
  onOpenServer(port: number): void;
  onWidth(width: PreviewWidth): void;
  onCopy(): void;
  onPopOut(): void;
  onClose(): void;
};

export function previewMoreItems(props: PreviewMoreProps): MenuItem[] {
  const servers = props.servers.map((server) => ({
    id: `server-${server.port}`,
    label: serverText(server),
    checked: server.port === props.openPort,
    run: () => props.onOpenServer(server.port),
  }));
  const widths = props.phone
    ? []
    : ORDER.map((each) => ({
        id: `width-${each}`,
        label: LABELS[each],
        checked: each === props.width,
        run: () => props.onWidth(each),
      }));
  const popOut = props.canPopOut ? [{ id: "pop", label: "Pop out", run: props.onPopOut }] : [];

  return [
    { id: "copy", label: "Copy host-local URL", run: props.onCopy },
    ...popOut,
    ...servers,
    ...widths,
    { id: "close", label: "Close preview", run: props.onClose },
  ];
}
