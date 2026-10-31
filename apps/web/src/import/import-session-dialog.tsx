import { useId, useState, useSyncExternalStore, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { Project } from "../contract/workspace/project-contract.ts";
import type { SessionRow } from "../contract/transfer/session-import-contract.ts";
import { selectConversation } from "../conversations/use-selected-conversation.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { Segmented } from "../ui/segmented.tsx";
import { ImportConfirm, type PickedSession } from "./import-confirm.tsx";
import { SessionList } from "./session-list.tsx";
import { importableHarnesses, pastedSessionId } from "./session-row-model.ts";
import { useSessionImport } from "./use-session-import.ts";
import "../styles/import.css";

const NO_SYNC = { subscribe: () => () => {}, snapshot: () => null };

export function ImportSessionDialog(props: {
  envKey: string;
  project: Project | null;
  onClose(): void;
}): ReactElement {
  const session = sessionFor(useEnvironments(), props.envKey);
  const sync = session?.sync ?? NO_SYNC;
  const snapshot = useSyncExternalStore(sync.subscribe, sync.snapshot);
  const harnesses = importableHarnesses(snapshot?.environment?.harnesses ?? []);
  const [harness, setHarness] = useState<Harness | null>(null);
  const [picked, setPicked] = useState<PickedSession | null>(null);
  const shownHarness = harness ?? harnesses[0] ?? null;
  const projectId = props.project?.project_id ?? "";
  const [state, start] = useSessionImport(session, projectId, (conversationId) => {
    props.onClose();
    selectConversation(conversationId);
  });

  if (session === null || props.project === null || shownHarness === null) {
    return (
      <ModalDialog title="Import a session" onClose={props.onClose}>
        <p className="modal-text muted">
          {session === null || props.project === null
            ? "That project is not available right now."
            : "This server runs no agent whose sessions Markhor can import."}
        </p>
      </ModalDialog>
    );
  }

  function pick(row: SessionRow, agent: Harness): void {
    if (row.conversation_id !== null) {
      props.onClose();
      selectConversation(row.conversation_id);
      return;
    }

    setPicked({
      harness: agent,
      nativeSessionId: row.native_session_id,
      title: row.title,
      maybeOpen: row.maybe_open,
    });
  }

  return (
    <ModalDialog title={`Import a session into ${props.project.name}`} wide onClose={props.onClose}>
      {picked === null ? (
        <PickSession
          session={session}
          projectId={projectId}
          harnesses={harnesses}
          harness={shownHarness}
          onHarness={setHarness}
          onPick={(row) => pick(row, shownHarness)}
          onPasted={(id) =>
            setPicked({ harness: shownHarness, nativeSessionId: id, title: id, maybeOpen: false })
          }
        />
      ) : (
        <ImportConfirm
          picked={picked}
          state={state}
          offline={snapshot?.connection !== "connected"}
          onImport={() => start(picked.harness, picked.nativeSessionId)}
          onBack={() => setPicked(null)}
        />
      )}
    </ModalDialog>
  );
}

function PickSession(props: {
  session: AppSession;
  projectId: string;
  harnesses: Harness[];
  harness: Harness;
  onHarness(harness: Harness): void;
  onPick(row: SessionRow): void;
  onPasted(id: string): void;
}): ReactElement {
  const inputId = useId();
  const [pasted, setPasted] = useState("");
  const id = pastedSessionId(pasted);

  return (
    <div className="import-pick">
      {props.harnesses.length > 1 && (
        <Segmented<Harness>
          label="Agent"
          options={props.harnesses.map((each) => ({ value: each, label: HARNESS_LABEL[each] }))}
          value={props.harness}
          onChange={props.onHarness}
        />
      )}
      <SessionList
        session={props.session}
        projectId={props.projectId}
        harness={props.harness}
        onPick={props.onPick}
      />
      <form
        className="import-by-id"
        onSubmit={(event) => {
          event.preventDefault();

          if (id !== null) {
            props.onPasted(id);
          }
        }}
      >
        <label htmlFor={inputId}>Or paste a session id</label>
        <input
          id={inputId}
          value={pasted}
          placeholder="0195d1c6-…"
          spellCheck={false}
          onChange={(event) => setPasted(event.target.value)}
        />
        <button type="submit" className="button small" disabled={id === null}>
          Next
        </button>
      </form>
    </div>
  );
}
