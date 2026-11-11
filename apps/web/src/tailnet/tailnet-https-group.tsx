import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { devicesQuery } from "../devices/devices-queries.ts";
import { describeServerFailure } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import { SettingsSwitch } from "../settings/page/settings-switch.tsx";
import { SettingsGroup, SettingsProblem } from "../settings/page/settings-row.tsx";
import { PanelTile } from "../connections/panel-tile.tsx";
import { TailnetIcon } from "../connections/panel-icons.tsx";
import { CopyAddress } from "./copy-address.tsx";
import { tailnetNote } from "./tailnet-https-copy.ts";
import { TailnetHttpsDialog } from "./tailnet-https-dialog.tsx";
import { tailnetKey, tailnetQuery } from "./tailnet-queries.ts";

/* owners only; the server refuses anyone else */
export function TailnetHttpsGroup(props: { session: AppSession }): ReactElement {
  const { session } = props;
  const client = useQueryClient();
  const devices = useQuery(devicesQuery(session));
  const query = useQuery({ ...tailnetQuery(session), enabled: devices.data?.can_manage === true });
  const [asking, setAsking] = useState(false);
  const [pending, setPending] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const state = query.data;

  async function change(turnOn: boolean): Promise<void> {
    setPending(true);
    setProblem(null);

    const result = await (turnOn
      ? session.api.turnOnTailnetHttps()
      : session.api.turnOffTailnetHttps());

    setPending(false);
    setAsking(false);

    if (result.kind !== "ok") {
      setProblem(describeServerFailure(result));
      return;
    }

    client.setQueryData(tailnetKey(session.environment.key), result.value);
  }

  if (devices.data?.can_manage !== true) {
    return <></>;
  }

  const on = state?.phase === "on";
  const failed = query.isError || state?.phase === "unavailable";

  return (
    <SettingsGroup title="HTTPS over Tailscale">
      <div className="panel-row">
        <PanelTile>
          <TailnetIcon />
        </PanelTile>
        <div className="panel-main">
          <span className="panel-name">HTTPS address</span>
          <p className="panel-line">
            {on && state.address ? (
              <span className="panel-mono">{state.address}</span>
            ) : (
              tailnetNote(state, query.isError)
            )}
          </p>
        </div>
        <div className="panel-actions">
          {on && state.address && <CopyAddress address={state.address} />}
          {failed && (
            <button type="button" className="button small" onClick={() => void query.refetch()}>
              Check again
            </button>
          )}
          {(on || state?.phase === "off") && (
            <SettingsSwitch
              label="HTTPS over Tailscale"
              checked={on}
              disabled={pending}
              onChange={(next) => (next ? setAsking(true) : void change(false))}
            />
          )}
        </div>
      </div>
      {problem && <SettingsProblem>{problem}</SettingsProblem>}
      {asking && state?.address && (
        <TailnetHttpsDialog
          address={state.address}
          pending={pending}
          onConfirm={() => void change(true)}
          onClose={() => setAsking(false)}
        />
      )}
    </SettingsGroup>
  );
}
