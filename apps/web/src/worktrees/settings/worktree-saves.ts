import type { QueryClient } from "@tanstack/react-query";
import { useSyncExternalStore } from "react";

import type { AppSession } from "../../app/app-session.ts";
import type { SetWorktreeSettings } from "../../contract/git/worktree-settings-contract.ts";
import { refreshWorktreeAction } from "../actions/worktree-action-refresh.ts";
import { refusalText } from "../actions/worktree-refusal-text.ts";
import {
  createSaveQueue,
  type SaveQueue,
  type SaveSlot,
  type SendSave,
} from "./worktree-save-queue.ts";

type EnvCopyPatch = { paths: string[] };

export const settingsSaves = createSaveQueue<SetWorktreeSettings>((older, newer) => ({
  ...older,
  ...newer,
}));

export const envCopySaves = createSaveQueue<EnvCopyPatch>((_older, newer) => newer);

export function settingsSaveKey(session: AppSession): string {
  return `${session.environment.key}:settings`;
}

export function envCopySaveKey(session: AppSession, projectId: string): string {
  return `${session.environment.key}:env-copy:${projectId}`;
}

export function sendSettings(
  session: AppSession,
  client: QueryClient,
): SendSave<SetWorktreeSettings> {
  return async (patch) => {
    const result = await session.api.setWorktreeSettings(patch);

    if (result.kind !== "ok") {
      return refusalText(result, session.environment.label);
    }

    await refreshWorktreeAction(client, session.environment.key, { settings: true });

    return null;
  };
}

export function sendEnvCopy(
  session: AppSession,
  client: QueryClient,
  projectId: string,
): SendSave<EnvCopyPatch> {
  return async (patch) => {
    const result = await session.api.setEnvCopy(projectId, patch);

    if (result.kind !== "ok") {
      return refusalText(result, session.environment.label);
    }

    await refreshWorktreeAction(client, session.environment.key, { envCopy: projectId });

    return null;
  };
}

export function useSettingsSaveFailed(): boolean {
  const settings = useSyncExternalStore(settingsSaves.subscribe, settingsSaves.failed);
  const envCopy = useSyncExternalStore(envCopySaves.subscribe, envCopySaves.failed);

  return settings || envCopy;
}

export function useSaveSlot<P>(queue: SaveQueue<P>, key: string): SaveSlot<P> {
  return useSyncExternalStore(queue.subscribe, () => queue.read(key));
}
