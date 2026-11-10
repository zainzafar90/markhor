import { lazy, Suspense, type ReactElement } from "react";

import { AppSessionContext } from "../app/app-context.tsx";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { useOwnedScriptLauncher } from "../scripts/use-script-launcher.ts";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import { paletteActionState, paletteCommands } from "./palette-commands.ts";
import type { PaletteInputs } from "./palette-inputs.ts";
import type { WorkspaceIndex } from "./use-workspace-index.ts";

const CommandPalette = lazy(() =>
  import("../palette/command-palette.tsx").then((module) => ({ default: module.CommandPalette })),
);

type PaletteHostProps = {
  open: boolean;
  index: WorkspaceIndex;
  inputs: PaletteInputs;
  onClose(): void;
};

/* off the first paint; prefetched when idle */
export function PaletteHost(props: PaletteHostProps): ReactElement | null {
  const environments = useEnvironments();
  const envKey = props.inputs.view.kind === "chat" ? props.inputs.chatEnvKey : null;
  const session = envKey === null ? props.inputs.session : sessionFor(environments, envKey);

  if (!props.open) {
    return null;
  }

  const inputs = session
    ? { ...props.inputs, session }
    : { ...props.inputs, selected: null, chatEnvKey: null };

  return (
    <AppSessionContext.Provider value={session ?? props.inputs.session}>
      <ScopedPalette key={session?.environment.key} {...props} inputs={inputs} />
    </AppSessionContext.Provider>
  );
}

function ScopedPalette(props: PaletteHostProps): ReactElement {
  const environments = useEnvironments();
  const startScript = useOwnedScriptLauncher();
  const owners = { sessionFor: (key: string) => sessionFor(environments, key), startScript };
  const newChat = useShortcutHint("chat.new");
  const projectSearch = useShortcutHint("search.project");
  const panelKeys = {
    terminal: useShortcutHint("panel.terminal")?.cap,
    diff: useShortcutHint("panel.diff")?.cap,
    preview: useShortcutHint("panel.preview")?.cap,
    files: useShortcutHint("panel.files")?.cap,
  };

  return (
    <Suspense fallback={null}>
      <CommandPalette
        index={props.index}
        actions={paletteActionState(
          props.inputs,
          (id) => props.index.chat(id)?.summary.project_id ?? null,
          {
            newChatKeys: newChat?.cap ?? "",
            projectSearchKeys: projectSearch?.cap ?? "",
            panelKeys,
          },
        )}
        commands={paletteCommands(props.inputs, owners)}
        onClose={props.onClose}
      />
    </Suspense>
  );
}
