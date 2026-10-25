import { lazy, Suspense, type ReactElement } from "react";

import { useScriptLauncher } from "../scripts/use-script-launcher.ts";
import { paletteActionState, paletteCommands, type PaletteInputs } from "./palette-commands.ts";
import type { WorkspaceIndex } from "./use-workspace-index.ts";

const CommandPalette = lazy(() =>
  import("../palette/command-palette.tsx").then((module) => ({ default: module.CommandPalette })),
);

/* off the first paint; prefetched when idle */
export function PaletteHost(props: {
  open: boolean;
  index: WorkspaceIndex;
  inputs: PaletteInputs;
  onClose(): void;
}): ReactElement | null {
  const launch = useScriptLauncher();

  if (!props.open) {
    return null;
  }

  return (
    <Suspense fallback={null}>
      <CommandPalette
        index={props.index}
        actions={paletteActionState(
          props.inputs,
          (id) => props.index.chat(id)?.summary.project_id ?? null,
        )}
        commands={paletteCommands(props.inputs, launch)}
        onClose={props.onClose}
      />
    </Suspense>
  );
}
