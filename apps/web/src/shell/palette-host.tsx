import { lazy, Suspense, type ReactElement } from "react";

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
  if (!props.open) {
    return null;
  }

  return (
    <Suspense fallback={null}>
      <CommandPalette
        index={props.index}
        actions={paletteActionState(props.inputs)}
        commands={paletteCommands(props.inputs)}
        onClose={props.onClose}
      />
    </Suspense>
  );
}
