import { useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { HUB_PEERS_KEY } from "../environments/hub-peers-key.ts";
import { ADD_MACHINE_STEPS } from "./onboarding-copy.ts";
import { OnboardingCommand } from "./onboarding-command.tsx";
import { planOf, statusText, type MachineInfo } from "./onboarding-machines-model.ts";

const PLAN_TONE = { scan: "ok", asleep: "muted", unreachable: "bad" } as const;

function MachineRow(props: { info: MachineInfo }): ReactElement {
  const { info } = props;

  return (
    <li className="onboarding-row">
      <span className="onboarding-row-name">{info.label}</span>
      <span className={`status-chip onboarding-chip-${PLAN_TONE[planOf(info)]}`}>
        {statusText(info)}
      </span>
    </li>
  );
}

function AddMachine(): ReactElement {
  const client = useQueryClient();
  const [open, setOpen] = useState(false);

  return (
    <div className="onboarding-add">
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
      <ul className="onboarding-list" aria-label="Machines">
        {props.infos.map((info) => (
          <MachineRow key={info.key} info={info} />
        ))}
      </ul>
      <AddMachine />
    </>
  );
}
