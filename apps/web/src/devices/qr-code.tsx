import { useMemo, type ReactElement } from "react";

import { encodeQr } from "./qr/qr-encode.ts";

const QUIET_ZONE = 4;

/* a scanner needs dark on light, whatever the page theme */
export function QrCode(props: { text: string; label: string }): ReactElement {
  const result = useMemo(() => encodeQr(props.text), [props.text]);

  if (result.kind === "too_long") {
    return (
      <p className="form-error" role="alert">
        This link is too long for a QR code. Copy the link instead.
      </p>
    );
  }

  const side = result.size + QUIET_ZONE * 2;
  const path = result.dark
    .flatMap((row, y) =>
      row.flatMap((dark, x) => (dark ? [`M${x + QUIET_ZONE} ${y + QUIET_ZONE}h1v1h-1z`] : [])),
    )
    .join("");

  return (
    <svg
      className="qr-code"
      viewBox={`0 0 ${side} ${side}`}
      role="img"
      aria-label={props.label}
      shapeRendering="crispEdges"
    >
      <rect width={side} height={side} fill="#ffffff" />
      <path d={path} fill="#000000" />
    </svg>
  );
}
