import { useId, useState, type ReactElement } from "react";

import type { PairingLink } from "../contract/workspace/device-contract.ts";
import { countdownText, secondsLeft } from "./pairing-countdown.ts";
import { buildPairingUrl } from "./pairing-link-url.ts";
import { QrCode } from "./qr-code.tsx";
import { useElapsedMs } from "./use-elapsed.ts";

type Copy = "idle" | "copied" | "failed";

export function PairingLinkCard(props: {
  link: PairingLink;
  address: string;
  onRenew(): void;
  onDone(): void;
}): ReactElement {
  const id = useId();
  const [copy, setCopy] = useState<Copy>("idle");
  const left = secondsLeft(props.link.ttl_secs, useElapsedMs(1_000));
  const built = buildPairingUrl(props.address, props.link.code);

  async function copyLink(): Promise<void> {
    if (built.kind !== "ok") {
      return;
    }

    try {
      await navigator.clipboard.writeText(built.url);
      setCopy("copied");
    } catch {
      setCopy("failed");
    }
  }

  if (built.kind === "invalid") {
    return (
      <div className="pair-link-actions">
        <p className="form-error" role="alert">
          {built.reason}
        </p>
        <button type="button" className="button small quiet" onClick={props.onRenew}>
          Back
        </button>
      </div>
    );
  }

  return (
    <div className="pair-link">
      {left > 0 ? <QrCode text={built.url} label="QR code for the pairing link" /> : null}
      <div className="pair-link-body">
        <label htmlFor={id}>Pairing link</label>
        <input id={id} readOnly value={built.url} onFocus={(event) => event.target.select()} />
        <p className="pair-link-timer" role="timer" aria-live="off">
          {left > 0 ? `Works once, for ${countdownText(left)} more.` : "This link has expired."}
        </p>
        {built.loopback && (
          <p className="form-error" role="alert">
            This address only works on this machine. Use the one your phone can reach.
          </p>
        )}
        <p className="env-meta">
          Scan with the phone camera, or paste the link into the home-screen app.
        </p>
        <div className="pair-link-actions">
          <button
            type="button"
            className="button small"
            disabled={left === 0}
            onClick={() => void copyLink()}
          >
            {copy === "copied" ? "Copied" : "Copy link"}
          </button>
          <button type="button" className="button small quiet" onClick={props.onRenew}>
            New link
          </button>
          <button type="button" className="button small quiet" onClick={props.onDone}>
            Done
          </button>
        </div>
        {copy === "failed" && (
          <p className="env-meta" role="status">
            Could not copy. Select the link and copy it by hand.
          </p>
        )}
      </div>
    </div>
  );
}
