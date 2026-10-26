import { useEffect, useState } from "react";

import type { HtmlRenderer } from "./share-file.ts";

/* the only door to the parser chunk */
export async function loadHtmlRenderer(): Promise<HtmlRenderer> {
  const module = await import("./share-html.ts");

  return module.renderShareHtml;
}

export type RendererState =
  | { kind: "idle" }
  | { kind: "ready"; render: HtmlRenderer }
  | { kind: "failed"; message: string };

export function useHtmlRenderer(wanted: boolean): RendererState {
  const [state, setState] = useState<RendererState>({ kind: "idle" });

  useEffect(() => {
    if (!wanted || state.kind !== "idle") {
      return;
    }

    void loadHtmlRenderer().then(
      (render) => setState({ kind: "ready", render }),
      (error: unknown) =>
        setState({
          kind: "failed",
          message: `The page builder could not load (${error instanceof Error ? error.message : "unknown error"}).`,
        }),
    );
  }, [wanted, state.kind]);

  return state;
}
