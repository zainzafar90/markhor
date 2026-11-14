import { Suspense, type ReactElement } from "react";

import { AppSessionContext } from "../app/app-context.tsx";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import type { PaletteInputs } from "./palette-inputs.ts";
import type { WorkspaceIndex } from "./use-workspace-index.ts";
import { lazyPane } from "../ui/lazy-pane.tsx";

const ScopedPalette = lazyPane(
  () => import("./chunks/palette-scoped.tsx"),
  (module) => module.ScopedPalette,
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
      <Suspense fallback={null}>
        <ScopedPalette
          key={session?.environment.key}
          index={props.index}
          inputs={inputs}
          onClose={props.onClose}
        />
      </Suspense>
    </AppSessionContext.Provider>
  );
}
