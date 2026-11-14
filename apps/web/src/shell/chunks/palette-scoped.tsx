import { Suspense, type ReactElement } from "react";

import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { useOwnedScriptLauncher } from "../../scripts/use-script-launcher.ts";
import { useShortcutHint } from "../../shortcuts/use-shortcut-hint.ts";
import { paletteActionState, paletteCommands } from "../palette-commands.ts";
import { useCompactRefusal } from "../../context/compact-palette-gate.ts";
import type { PaletteInputs } from "../palette-inputs.ts";
import type { WorkspaceIndex } from "../use-workspace-index.ts";
import { lazyPane } from "../../ui/lazy-pane.tsx";

const CommandPalette = lazyPane(
  () => import("../../palette/command-palette.tsx"),
  (module) => module.CommandPalette,
);

export type ScopedPaletteProps = {
  index: WorkspaceIndex;
  inputs: PaletteInputs;
  onClose(): void;
};

export function ScopedPalette(props: ScopedPaletteProps): ReactElement {
  const environments = useEnvironments();
  const startScript = useOwnedScriptLauncher();
  const owners = { sessionFor: (key: string) => sessionFor(environments, key), startScript };
  const newChat = useShortcutHint("chat.new");
  const projectSearch = useShortcutHint("search.project");
  const compactRefusal = useCompactRefusal(props.inputs.session, props.inputs.selected);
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
        actions={{
          ...paletteActionState(
            props.inputs,
            (id) => props.index.chat(id)?.summary.project_id ?? null,
            {
              newChatKeys: newChat?.cap ?? "",
              projectSearchKeys: projectSearch?.cap ?? "",
              panelKeys,
            },
          ),
          compactRefusal,
        }}
        commands={paletteCommands(props.inputs, owners)}
        onClose={props.onClose}
      />
    </Suspense>
  );
}
