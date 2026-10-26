export const TALL_FILLER = 110;

export const SHORT_FILLER = 20;

export function flowchartSource(nodes: number, seed: number): string {
  const lines = ["flowchart TD"];

  for (let at = 1; at < nodes; at += 1) {
    lines.push(`  N${at}["step ${seed}-${at}"] --> N${at + 1}["step ${seed}-${at + 1}"]`);

    if (at % 5 === 0 && at + 7 < nodes) {
      lines.push(`  N${at} --> N${at + 7}`);
    }
  }

  return lines.join("\n");
}

export function mermaidFence(source: string): string {
  return ["```mermaid", source, "```"].join("\n");
}

export function diagramPrompt(source: string, fillerLines: number = TALL_FILLER): string {
  const filler = Array.from({ length: fillerLines }, (_, line) => `line ${line + 1}`);

  return [`diagram`, "", mermaidFence(source), "", ...filler].join("\n");
}

/* distinct formulas, so none repeats from the cache */
export function formulaPrompt(count: number, round: number): string {
  const formulas = Array.from(
    { length: count },
    (_, at) => `\\(a_{${round}${at}} + b_{${at}}^{2}\\)`,
  );

  return `formulas ${formulas.join(" ")}`;
}

/* unresolvable hosts expose any leaked request */
export const REMOTE_HOST = "bench-remote.invalid";

export function remoteImagePrompt(count: number, round: number): string {
  const images = Array.from(
    { length: count },
    (_, at) => `![shot ${at}](https://${REMOTE_HOST}/${round}/${at}.png)`,
  );

  return `images ${images.join(" ")}`;
}
