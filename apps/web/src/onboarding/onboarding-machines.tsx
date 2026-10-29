import { useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { StatusRing } from "../status/status-ring.tsx";
import { HUB_PEERS_KEY } from "../environments/hub-peers-key.ts";
import { ADD_MACHINE_STEPS } from "./onboarding-copy.ts";
import { OnboardingCommand } from "./onboarding-command.tsx";
import {
  machineNote,
  machineRing,
  peerIndex,
  statusText,
  type MachineInfo,
} from "./onboarding-machines-model.ts";
import { machineForm, machineLook } from "./onboarding-object-state.ts";
import { MachineFigure } from "./objects/machine-figure.tsx";

function MachineChip(props: { info: MachineInfo }): ReactElement {
  const ring = machineRing(props.info);

  return (
    <span className="onboarding-chip">
      <StatusRing
        status={ring === "shelved" ? "queued" : ring}
        shelved={ring === "shelved"}
        decorative
      />
      {statusText(props.info)}
    </span>
  );
}

function MachineCard(props: { info: MachineInfo; peerIndex: number }): ReactElement {
  const { info } = props;

  return (
    <li className="onboarding-machine-card" data-status={info.status}>
      <MachineFigure form={machineForm(info, props.peerIndex)} look={machineLook(info)} />
      <div className="onboarding-machine-name">
        <span className="onboarding-row-name">{info.label}</span>
        <MachineChip info={info} />
      </div>
      <p className="onboarding-machine-note">{machineNote(info)}</p>
    </li>
  );
}

function AddMachine(): ReactElement {
  const client = useQueryClient();
  const [open, setOpen] = useState(false);

  return (
    <div className="onboarding-add">
      <div className="onboarding-add-head">
        <button
          type="button"
          className="button small"
          aria-expanded={open}
          aria-controls="onboarding-add-machine"
          onClick={() => setOpen(!open)}
        >
          Add a machine
        </button>
        {open && (
          <span className="onboarding-hint-text">
            Run this on the new machine. The token goes through the pipe.
          </span>
        )}
      </div>
      {open && (
        <div id="onboarding-add-machine" className="onboarding-drop">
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
        </div>
      )}
    </div>
  );
}

export function OnboardingMachines(props: { infos: readonly MachineInfo[] }): ReactElement {
  return (
    <>
      <ul className="onboarding-machines" aria-label="Machines">
        {props.infos.map((info, at) => (
          <MachineCard key={info.key} info={info} peerIndex={peerIndex(props.infos, at)} />
        ))}
      </ul>
      <AddMachine />
    </>
  );
}
