import { Suspense, useCallback, useMemo, useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { TransferProgressView, TransferRecoveryView } from "./transfer-progress-view.tsx";
import { recoveryNote } from "./transfer-progress.ts";
import { TransferPlanPhase } from "./transfer-plan-phase.tsx";
import { machineLabel, type MoveEnv } from "./transfer-machines.ts";
import { useHeldAccounts, useMovePreview } from "./use-move-preview.ts";
import { useMoveRefresh } from "./use-move-refresh.ts";
import { useMoveRun } from "./use-move-run.ts";
import { lazyPane } from "../ui/lazy-pane.tsx";

const NewProjectDialog = lazyPane(
  () => import("../projects/new-project-dialog.tsx"),
  (module) => module.NewProjectDialog,
);

type SheetBodyProps = {
  conversationId: string;
  source: MoveEnv;
  targets: readonly MoveEnv[];
  fixedTargetKey: string | null;
  resume: string | null;
  hub: AppSession;
  sourceSession: AppSession;
  onOpenChat(conversationId: string): void;
  onClose(): void;
};

export function TransferSheetBody(props: SheetBodyProps): ReactElement {
  const { sessions } = useEnvironments();
  const { source, targets, conversationId } = props;
  const [targetKey, setTargetKey] = useState(props.fixedTargetKey ?? targets[0]?.key ?? "");
  const [accountId, setAccountId] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);
  const target = targets.find((each) => each.key === targetKey) ?? targets[0];
  const envKeys = useMemo(() => sessions.map((s) => s.environment.key), [sessions]);
  const refresh = useMoveRefresh(envKeys);
  const { run, start, cancel, reread, undoResumed, reset } = useMoveRun({
    hub: props.hub.api,
    resume: props.resume,
    onView: refresh,
  });
  const failed = run.kind === "failed" ? run : null;
  const recovery = recoveryNote(failed?.message ?? null, failed?.recover ?? null);
  const planning = recovery === null && (run.kind === "idle" || run.kind === "failed");
  const request = useMemo(
    () =>
      planning && target
        ? {
            conversation_id: conversationId,
            source: source.machine,
            target: target.machine,
            target_account: accountId ?? undefined,
          }
        : null,
    [planning, target, conversationId, source, accountId],
  );
  const { state: preview, reload } = useMovePreview(props.hub.api, request);
  const accounts = useHeldAccounts(preview, target?.key ?? "");
  const pickTarget = useCallback((key: string) => {
    setTargetKey(key);
    setAccountId(null);
  }, []);
  const refs = useMemo(() => sessions.map((s) => s.environment), [sessions]);
  const closeAdd = useCallback(() => {
    setAdding(false);
    reload();
  }, [reload]);

  if (run.kind === "tracking") {
    return (
      <TransferProgressView
        view={run.view}
        targetName={machineLabel(refs, run.view.target)}
        problem={run.problem}
        onOpen={() => {
          props.onOpenChat(run.view.target_conversation_id);
          props.onClose();
        }}
        onTryAgain={reset}
        onCancel={cancel}
      />
    );
  }

  if (recovery !== null && failed?.recover != null) {
    const id = failed.recover;

    return (
      <TransferRecoveryView
        note={recovery}
        onResolve={() => reread(id)}
        onCancel={() => undoResumed(id)}
      />
    );
  }

  if (!planning || !target) {
    return (
      <p role="status" className="transfer-checking">
        {run.kind === "starting" ? "Starting the move…" : "Reading the move…"}
      </p>
    );
  }

  return (
    <>
      <TransferPlanPhase
        conversationId={conversationId}
        targets={targets}
        target={target}
        targetLocked={props.fixedTargetKey !== null}
        preview={preview}
        startProblem={run.kind === "failed" ? run.message : null}
        sourceSession={props.sourceSession}
        accounts={accounts}
        accountId={accountId}
        onAccount={setAccountId}
        onTarget={pickTarget}
        onReload={reload}
        onAddProject={() => setAdding(true)}
        onMove={() => request && start(request)}
      />
      {adding && (
        <Suspense fallback={null}>
          <NewProjectDialog envKey={target.key} tab="open" onClose={closeAdd} />
        </Suspense>
      )}
    </>
  );
}
