import type { ReactElement } from "react";

import type { ApiResult } from "../api/api-result.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import type { RewindRequest } from "../contract/transfer/rewind-contract.ts";
import type { RewindReply } from "../contract/transfer/rewind-reply-contract.ts";
import { capChoicesForAgent } from "./gate/rewind-gate.ts";
import type { Choice } from "./rewind-choices.ts";
import { REWIND_COPY, type RewindCopy } from "./rewind-copy.ts";
import { RewindFilesList } from "./rewind-files-list.tsx";
import type { PreparedRewind } from "./rewind-preview.ts";
import { useRewindDialog, type RewindMode } from "./use-rewind-dialog.ts";
import "../styles/rewind.css";

function ChoiceButton(props: {
  label: string;
  choice: Choice;
  primary?: boolean;
  busy: boolean;
  onPick(): void;
}): ReactElement {
  const off = !props.choice.enabled;

  return (
    <button
      type="button"
      className={props.primary ? "button primary" : "button"}
      aria-disabled={off || props.busy || undefined}
      title={props.choice.enabled ? undefined : props.choice.reason}
      onClick={() => {
        if (!off && !props.busy) {
          props.onPick();
        }
      }}
    >
      {props.label}
    </button>
  );
}

function Reasons(props: { reasons: readonly string[] }): ReactElement | null {
  const unique = [...new Set(props.reasons)];

  return unique.length === 0 ? null : (
    <ul className="rewind-reasons">
      {unique.map((reason) => (
        <li key={reason}>{reason}</li>
      ))}
    </ul>
  );
}

function reasonOf(choice: Choice | null): string[] {
  return choice !== null && !choice.enabled ? [choice.reason] : [];
}

export function RewindDialog(props: {
  store: TranscriptStore;
  blockId: string;
  /* false: agent cannot rewind its chat */
  agentForks?: boolean;
  onClose(): void;
  /* retry/edit: own words, read preview, own send */
  copy?: RewindCopy;
  prepared?: PreparedRewind;
  onRewound?(reply: RewindReply): void;
  rewind?(request: RewindRequest): Promise<ApiResult<RewindReply>>;
}): ReactElement {
  const copy = props.copy ?? REWIND_COPY;
  const state = useRewindDialog(props.store, props.blockId, props.onClose, {
    prepared: props.prepared,
    onRewound: props.onRewound,
    rewind: props.rewind,
  });
  const { preview } = state;
  const choices = state.choices && capChoicesForAgent(state.choices, props.agentForks ?? true);
  const working = state.submit.kind === "working";
  const pick = (mode: RewindMode) => () => state.run(mode);

  return (
    <ModalDialog title={copy.title} onClose={props.onClose}>
      <div className="rewind-dialog">
        {state.loading && <p role="status">Checking what can go back…</p>}
        {state.error !== null && (
          <p role="alert">
            {state.error}{" "}
            <button type="button" className="link-button" onClick={state.retry}>
              Try again
            </button>
          </p>
        )}
        {preview && choices && (
          <>
            <p className="rewind-summary">{copy.summary(preview.turns)}</p>
            {preview.files.state === "available" && preview.files.files.length > 0 && (
              <RewindFilesList
                files={preview.files.files}
                skipped={preview.files.skipped}
                unticked={state.unticked}
                disabled={working}
                onToggle={state.toggle}
              />
            )}
            <Reasons
              reasons={[
                ...reasonOf(choices.chatOnly),
                ...(preview.chat.state === "available" ? reasonOf(choices.chatAndFiles) : []),
                ...(state.blocked === null ? [] : [state.blocked]),
              ]}
            />
            <div className="rewind-actions">
              <button type="button" className="button" onClick={props.onClose}>
                Cancel
              </button>
              {choices.filesOnly !== null && (
                <ChoiceButton
                  label="Rewind files only"
                  choice={choices.filesOnly}
                  busy={working || state.blocked !== null}
                  onPick={pick("files_only")}
                />
              )}
              <ChoiceButton
                label={copy.chatOnly}
                choice={choices.chatOnly}
                busy={working || state.blocked !== null}
                onPick={pick("chat_only")}
              />
              <ChoiceButton
                label={copy.chatAndFiles}
                choice={choices.chatAndFiles}
                primary
                busy={working || state.blocked !== null}
                onPick={pick("chat_and_files")}
              />
            </div>
            {working && <p role="status">{copy.working}</p>}
            {state.submit.kind === "failed" && <p role="alert">{state.submit.message}</p>}
          </>
        )}
      </div>
    </ModalDialog>
  );
}
