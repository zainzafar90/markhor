import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { devicesQuery } from "../devices/devices-queries.ts";
import { describeServerFailure } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../settings/page/settings-row.tsx";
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

  return (
    <SettingsGroup title="HTTPS over Tailscale">
      <SettingsRow title="HTTPS address" note={tailnetNote(state, query.isError)}>
        {state?.phase === "off" && (
          <button type="button" className="button small" onClick={() => setAsking(true)}>
            Turn on HTTPS
          </button>
        )}
        {state?.phase === "on" && (
          <button
            type="button"
            className="button small"
            disabled={pending}
            onClick={() => void change(false)}
          >
            {pending ? "Turning off…" : "Turn off"}
          </button>
        )}
        {(query.isError || state?.phase === "unavailable") && (
          <button type="button" className="button small" onClick={() => void query.refetch()}>
            Check again
          </button>
        )}
      </SettingsRow>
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
