import { queueFindQuery } from "../find/find-handoff.ts";
import type { SearchHit } from "../contract/conversation/search-contract.ts";
import type { JumpTarget } from "../transcript/run/transcript-phase.ts";

type Jumpable = {
  sync: { view(conversationId: string): { jumpTo(target: JumpTarget): Promise<void> } };
};

export type PaletteOwners<S extends Jumpable> = {
  sessionFor(envKey: string): S | null;
  startScript(owner: S, conversationId: string, name: string): void;
};

export type PickShell = {
  panelOpen: boolean;
  toChat(): void;
  open(conversationId: string): void;
  togglePanel(): void;
};

type ScriptPick = { envKey: string; conversationId: string; name: string };

/* picks run on their own server, not selection's */
export function openOwnedHit<S extends Jumpable>(
  owners: PaletteOwners<S>,
  shell: PickShell,
  envKey: string,
  hit: SearchHit,
  query: string,
): void {
  const owner = owners.sessionFor(envKey);

  if (owner === null) {
    console.warn("markhor: search hit from a server that is gone", envKey);
    return;
  }

  shell.toChat();
  shell.open(hit.conversation_id);
  queueFindQuery(hit.conversation_id, query);
  void owner.sync.view(hit.conversation_id).jumpTo({
    blockId: hit.block_id,
    ordinal: hit.ordinal,
  });
}

export function runOwnedScript<S extends Jumpable>(
  owners: PaletteOwners<S>,
  shell: PickShell,
  pick: ScriptPick,
): void {
  const owner = owners.sessionFor(pick.envKey);

  if (owner === null) {
    console.warn("markhor: script from a server that is gone", pick.envKey);
    return;
  }

  if (!shell.panelOpen) {
    shell.togglePanel();
  }

  owners.startScript(owner, pick.conversationId, pick.name);
}
