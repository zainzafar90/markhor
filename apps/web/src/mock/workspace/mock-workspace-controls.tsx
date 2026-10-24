import { useId, useState, type ReactElement } from "react";

import type { MockApi } from "../mock-api.ts";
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

/* dev-only: second environment and publish faults */
export function MockWorkspaceControls(props: {
  mock: MockApi;
  extras: readonly MockApi[];
}): ReactElement {
  const faultId = useId();
  const [fault, setFault] = useState(props.mock.server.journal.workspace.publishFault);
  const [offline, setOffline] = useState(() =>
    props.extras.map((extra) => extra.network().mode === "offline"),
  );

  return (
    <>
      <label htmlFor={faultId}>Publish</label>
      <select
        id={faultId}
        value={fault}
        onChange={(event) => {
          const next = PUBLISH_FAULTS.find((each) => each === event.target.value) ?? "none";

          setPublishFault(props.mock, next);
          setFault(next);
        }}
      >
        {PUBLISH_FAULTS.map((each) => (
          <option key={each} value={each}>
            {FAULT_LABEL[each]}
          </option>
        ))}
      </select>
      {props.extras.map((extra, index) => (
        <label key={extra.server.journal.environmentId} className="mock-check">
          <input
            type="checkbox"
            checked={offline[index] ?? false}
            onChange={(event) => {
              extra.setNetwork({ mode: event.target.checked ? "offline" : "online" });
              setOffline((current) =>
                current.map((value, at) => (at === index ? event.target.checked : value)),
              );
            }}
          />
          Second server offline
        </label>
      ))}
    </>
  );
}
