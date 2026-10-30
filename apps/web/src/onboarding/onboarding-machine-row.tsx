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
import { ExpandRow } from "./onboarding-row.tsx";

function MachineSummary(props: { info: MachineInfo }): ReactElement {
  const { info } = props;
  const ring = machineRing(info);

  return (
    <span className="setup-machine">
      <StatusRing
        status={ring === "shelved" ? "queued" : ring}
        shelved={ring === "shelved"}
        decorative
      />
      <span className="setup-machine-name" title={info.label}>
        {info.label}
      </span>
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

/* a machine that cannot answer says why in its row */
function noteOf(infos: readonly MachineInfo[]): string | null {
  const stuck = infos.find((info) => planOf(info) !== "scan");

  return stuck === undefined ? null : machineNote(stuck);
}

export function OnboardingMachineRow(props: { infos: readonly MachineInfo[] }): ReactElement {
  const id = useId();
  const [open, setOpen] = useState(false);

  return (
    <ExpandRow
      id={id}
      label={props.infos.length === 1 ? "Machine" : "Machines"}
      note={noteOf(props.infos)}
      open={open}
      onToggle={() => setOpen(!open)}
      summary={
        <span className="setup-stack">
          {props.infos.map((info) => (
            <MachineSummary key={info.key} info={info} />
          ))}
        </span>
      }
    >
      <AddMachine />
    </ExpandRow>
  );
}
