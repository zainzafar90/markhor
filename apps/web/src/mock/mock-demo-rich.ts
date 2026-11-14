import { TINY_PNG_DATA_URL } from "./mock-demo-images.ts";
import type { SeedTurn } from "./mock-seed.ts";

const FLOW = [
  "```mermaid",
  "flowchart TD",
  "  A[Prompt] --> B{Queue idle?}",
  "  B -- yes --> C[Start run]",
  "  B -- no --> D[Wait]",
  "  C --> E[Stream reply]",
  "  D --> C",
  "  E --> F[Render rich blocks]",
  "```",
].join("\n");

const SEQUENCE = [
  "```mermaid",
  "sequenceDiagram",
  "  participant U as You",
  "  participant S as Server",
  "  participant A as Agent",
  "  U->>S: send prompt",
  "  S->>A: start turn",
  "  A-->>S: stream text",
  "  S-->>U: events",
  "```",
].join("\n");

const DIAGRAMS: SeedTurn = {
  prompt: "Draw the send path as diagrams",
  reply: [
    "Here is the send path as a flowchart:",
    "",
    FLOW,
    "",
    "And the same trip as a sequence:",
    "",
    SEQUENCE,
    "",
    "This one has a mistake, so it stays source with the reason:",
    "",
    "```mermaid",
    "flowchart TD",
    "  A --> --> B",
    "```",
    "",
    "A fence tagged `mmd` is not a diagram:",
    "",
    "```mmd",
    "graph TD; A-->B",
    "```",
  ].join("\n"),
};

const MATH: SeedTurn = {
  prompt: "Show the retry maths",
  reply: [
    "The delay after attempt \\(n\\) is \\(d_n = d_0 \\cdot 2^{n}\\), capped at 30 s.",
    "",
    "$$\\sum_{k=0}^{n} 2^k = 2^{n+1} - 1$$",
    "",
    "A bracket block works too:",
    "",
    "\\[ \\int_0^1 x^2\\,dx = \\tfrac{1}{3} \\]",
    "",
    "```math",
    "\\begin{pmatrix} 1 & 2 \\\\ 3 & 4 \\end{pmatrix}",
    "```",
    "",
    "Prices such as $5 to $10 stay text. A broken formula \\(\\frac{1}{\\) shows as code.",
  ].join("\n"),
};

const IMAGES: SeedTurn = {
  prompt: "Show me the hero image",
  reply: [
    "A listed repo image:",
    "",
    "![hero banner](public/hero.png)",
    "",
    "A path that is not in the chat's file list: ![gone](docs/missing.png)",
    "",
    "A remote image waits for a tap: ![pixel](https://example.com/pixel.png)",
    "",
    `A small inline image: ![checker](${TINY_PNG_DATA_URL})`,
    "",
    "An http image is only a link: ![old](http://example.com/old.png)",
  ].join("\n"),
};

const TABLE = [
  "| Run | Status | Started | Tokens in | Tokens out | Tool calls | Duration | Notes |",
  "| :-- | :-: | --: | --: | --: | --: | --: | :-- |",
  "| 1 | completed | 09:01 | 1,204 | 388 | 4 | 12 s | first try, nothing to retry on this run |",
  "| 2 | failed | 09:14 | 2,310 | 95 | 1 | 3 s | the queue paused until resumed by hand |",
  "| 3 | completed | 09:20 | 1,876 | 640 | 7 | 21 s | resumed, then drained |",
].join("\n");

const CALLOUTS = ["NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"]
  .map((kind) => `> [!${kind}]\n> A ${kind.toLowerCase()} callout with **bold** and \`code\`.`)
  .join("\n\n");

const RICH: SeedTurn = {
  prompt: "Summarise the run table with notes",
  reply: [
    "Three runs, with a wide table you can copy:",
    "",
    TABLE,
    "",
    CALLOUTS,
    "",
    "Open the details if you want the long version:",
    "",
    "<details>",
    "<summary>Why run 2 failed</summary>",
    "",
    "The agent hit a rate limit.[^1] Press <kbd>Cmd</kbd>+<kbd>R</kbd> to resume.",
    "",
    "</details>",
    "",
    "Water is H<sub>2</sub>O and area is x<sup>2</sup>.<br>This line follows a break.",
    "",
    "```ts title=src/queue.ts",
    "export function drain(queue: Queue): void {",
    "  for (const command of queue.pending()) {",
    "    command.start();",
    "  }",
    "}",
    "```",
    "",
    "[^1]: The limit resets every five hours.",
  ].join("\n"),
};

const LONG_LINE =
  "scp ~/explore/deesign-runs/stage-harbor-3/shots/result.json zain@markhor.example:~/deesign-runs/stage-harbor-3/shots/result.json";

const INLINE_CODE: SeedTurn = {
  prompt: "Show inline code and code blocks",
  reply: [
    "Open `src/lib/format-price.ts`, switch to `web-inline-code-chips` and run `pnpm test`.",
    "",
    "A long path wraps: `~/deesign-runs/stage-harbor-3/shots/with/a/very/long/folder/name/that/keeps/going/result.json` then more words.",
    "",
    "```bash",
    LONG_LINE,
    "```",
    "",
    "```",
    "plain block with no language",
    "```",
  ].join("\n"),
};

export const RICH_TURNS: readonly SeedTurn[] = [DIAGRAMS, MATH, IMAGES, RICH, INLINE_CODE];
