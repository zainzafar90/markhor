import { useState, type ReactElement } from "react";

import { SelectField } from "../../ui/select-field.tsx";
import type { MockApi } from "../mock-api.ts";
import { MockSwitch } from "../controls/mock-switch.tsx";
import { PUBLISH_FAULTS, type PublishFault } from "./mock-workspace-state.ts";

function setPublishFault(mock: MockApi, fault: PublishFault): void {
  mock.server.journal.workspace.publishFault = fault;
}

const FAULT_LABEL: Record<PublishFault, string> = {
  none: "Publishes fine",
  gh_missing: "gh missing",
  gh_logged_out: "gh logged out",
  push_rejected: "Push rejected",
  git_timeout: "Git times out",
};

const FAULTS = PUBLISH_FAULTS.map((value) => ({ value, label: FAULT_LABEL[value] }));

/* dev-only: second environment and publish faults */
export function MockWorkspaceControls(props: {
  mock: MockApi;
  extras: readonly MockApi[];
}): ReactElement {
  const [fault, setFault] = useState(props.mock.server.journal.workspace.publishFault);
  const [offline, setOffline] = useState(() =>
    props.extras.map((extra) => extra.network().mode === "offline"),
  );

  return (
    <>
      <span className="mock-caption">Publish</span>
      <SelectField
        compact
        label="Publish"
        choices={FAULTS}
        value={fault}
        onChange={(next) => {
          setPublishFault(props.mock, next);
          setFault(next);
        }}
      />
      {props.extras.map((extra, index) => (
        <MockSwitch
          key={extra.server.journal.environmentId}
          label="Second server offline"
          checked={offline[index] ?? false}
          onChange={(next) => {
            extra.setNetwork({ mode: next ? "offline" : "online" });
            setOffline((current) => current.map((value, at) => (at === index ? next : value)));
          }}
        />
      ))}
    </>
  );
}
