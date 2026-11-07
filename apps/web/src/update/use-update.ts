import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { describeServerFailure } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { UpdateStatus } from "../contract/workspace/update-contract.ts";
import { readDismissed, writeDismissed } from "./update-dismissed.ts";
import { updateKey, updateQuery } from "./update-queries.ts";

export type UpdateControl = {
  status: UpdateStatus | undefined;
  dismissed: string | null;
  sending: boolean;
  problem: string | null;
  install(): void;
  dismiss(marker: string): void;
};

export function useUpdate(session: AppSession, onDismissed?: () => void): UpdateControl {
  const client = useQueryClient();
  const envKey = session.environment.key;
  const query = useQuery(updateQuery(session));
  const [dismissed, setDismissed] = useState(() => readDismissed(envKey));
  const [sending, setSending] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  async function install(): Promise<void> {
    setSending(true);
    setProblem(null);

    const result = await session.api.installUpdate();

    setSending(false);

    if (result.kind !== "ok") {
      setProblem(describeServerFailure(result));
      return;
    }

    client.setQueryData(updateKey(envKey), result.value);
  }

  return {
    status: query.data,
    dismissed,
    sending,
    problem,
    install: () => void install(),
    dismiss: (marker) => {
      writeDismissed(envKey, marker);
      setDismissed(marker);
      onDismissed?.();
    },
  };
}
