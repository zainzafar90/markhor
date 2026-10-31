import type { ReactElement } from "react";

import type { DeviceInfo } from "../contract/workspace/device-contract.ts";

/* the device being used signs itself out, so it says so */
export function revokeWarning(device: DeviceInfo): string {
  return device.current
    ? "This is the device you are using. Revoking it signs you out of this server."
    : `Revoke ${device.name}? It stops working right away and must pair again.`;
}

export function DeviceRevokeConfirm(props: {
  device: DeviceInfo;
  busy: boolean;
  onConfirm(): Promise<boolean>;
  onCancel(): void;
}): ReactElement {
  async function confirm(): Promise<void> {
    if (await props.onConfirm()) {
      props.onCancel();
    }
  }

  return (
    <div className="device-confirm" role="group" aria-label={`Revoke ${props.device.name}`}>
      <p>{revokeWarning(props.device)}</p>
      <button
        type="button"
        className="button small danger"
        disabled={props.busy}
        onClick={() => void confirm()}
      >
        {props.device.current ? "Revoke and sign out" : "Revoke"}
      </button>
      <button type="button" className="button small quiet" onClick={props.onCancel}>
        Cancel
      </button>
    </div>
  );
}
