import { useQueryClient } from "@tanstack/react-query";
import { useId, useState, type ReactElement } from "react";

import { HUB_PEERS_KEY } from "../environments/hub-peers-key.ts";
import { StatusRing } from "../status/status-ring.tsx";
import { ADD_MACHINE_STEPS } from "./onboarding-copy.ts";
import { OnboardingCommand } from "./onboarding-command.tsx";
import {
  machineNote,
  machineRing,
  planOf,
  statusText,
  type MachineInfo,
} from "./onboarding-machines-model.ts";
import { ExpandRow, SetupRow } from "./onboarding-row.tsx";

function MachineStatus(props: { info: MachineInfo }): ReactElement {
  const { info } = props;
  const ring = machineRing(info);

  return (
    <span className="setup-machine">
      <StatusRing
        status={ring === "shelved" ? "queued" : ring}
        shelved={ring === "shelved"}
        decorative
      />
      <span className="setup-muted">{statusText(info)}</span>
    </span>
  );
}

function AddMachine(): ReactElement {
  const client = useQueryClient();

  return (
    <>
      <p className="setup-note">Run this on the new machine. The token goes through the pipe.</p>
      {ADD_MACHINE_STEPS.map((each) => (
        <OnboardingCommand key={each.command} label={each.label} command={each.command} />
      ))}
      <button
        type="button"
        className="button small"
        onClick={() => void client.invalidateQueries({ queryKey: HUB_PEERS_KEY })}
      >
        Check again
      </button>
    </>
  );
}

function noteOf(info: MachineInfo): string | undefined {
  return planOf(info) === "scan" ? undefined : machineNote(info);
}

export function OnboardingMachineRows(props: { infos: readonly MachineInfo[] }): ReactElement {
  const id = useId();
  const [open, setOpen] = useState(false);

  return (
    <ul className="setup-rows">
      {props.infos.map((info) => (
        <SetupRow key={info.key} label={info.label} note={noteOf(info)}>
          <MachineStatus info={info} />
        </SetupRow>
      ))}
      <ExpandRow
        id={id}
        label="Add a machine"
        note={null}
        open={open}
        onToggle={() => setOpen(!open)}
        summary={null}
      >
        <AddMachine />
      </ExpandRow>
    </ul>
  );
}
