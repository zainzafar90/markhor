import type { ReactElement } from "react";

import { ConnectionDot } from "../../connection/connection-status.tsx";
import { ENV_STATUS_LABEL } from "../../environments/environment-status.ts";
import {
  useEnvironments,
  useEnvironmentStatuses,
} from "../../environments/environments-context.tsx";

/* one dot per environment; the title carries its status */
export function DeckEnvDots(): ReactElement {
  const { sessions } = useEnvironments();
  const statuses = useEnvironmentStatuses();

  return (
    <ul className="deck-envs" aria-label="Environments">
      {sessions.map((session) => {
        const { key, label, current } = session.environment;
        const status = statuses.get(key) ?? "connecting";

        return (
          <li
            key={key}
            className="deck-env"
            data-status={status}
            title={`${label} · ${ENV_STATUS_LABEL[status]}`}
          >
            {current ? <ConnectionDot /> : <span className="deck-env-dot" aria-hidden="true" />}
            <span>{label}</span>
          </li>
        );
      })}
    </ul>
  );
}
