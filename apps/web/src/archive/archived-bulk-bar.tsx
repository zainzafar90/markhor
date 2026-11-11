import { useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { staleKeys } from "../environments/env-invalidation.ts";
import {
  chosenEntries,
  restorableIds,
  unarchiveEntries,
  type ArchivedEntry,
} from "./archived-selection.ts";

export function ArchivedBulkBar(props: {
  entries: readonly ArchivedEntry[];
  chosen: ReadonlySet<string>;
  onChosen(next: ReadonlySet<string>): void;
}): ReactElement {
  const queryClient = useQueryClient();
  const [busy, setBusy] = useState(false);
  const [failedCount, setFailedCount] = useState(0);
  const picked = chosenEntries(props.entries, props.chosen);
  const all = restorableIds(props.entries);
  const allChosen = all.length > 0 && picked.length === all.length;

  async function restore(): Promise<void> {
    setBusy(true);
    const { restored, failed } = await unarchiveEntries(picked);

    setBusy(false);
    setFailedCount(failed.length);
    props.onChosen(new Set(failed.map((entry) => entry.chat.conversation_id)));
    new Set(restored.map((entry) => entry.session.environment.key)).forEach((envKey) =>
      staleKeys(envKey, null).forEach(
        (queryKey) => void queryClient.invalidateQueries({ queryKey }),
      ),
    );
  }

  return (
    <div className="archived-bulk">
      <button
        type="button"
        className="button small"
        disabled={busy || all.length === 0}
        onClick={() => props.onChosen(allChosen ? new Set() : new Set(all))}
      >
        {allChosen ? "Clear selection" : "Select all"}
      </button>
      <button
        type="button"
        className="button small"
        hidden={picked.length === 0}
        disabled={busy || picked.length === 0}
        onClick={() => void restore()}
      >
        {busy ? "Unarchiving…" : `Unarchive ${picked.length}`}
      </button>
      {failedCount > 0 && (
        <span className="form-error" role="alert">
          {failedCount} could not be restored.
        </span>
      )}
    </div>
  );
}
