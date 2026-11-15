import type { MockApi } from "./mock-api.ts";
import { countSeededOutput } from "./mock-summary.ts";
import type { DiffFile } from "../contract/git/git-contract.ts";
import { seedConversation } from "./mock-seed.ts";
import { seedDiff, textFile } from "./workspace/mock-workspace-seed.ts";

type Placement = { projectId: string; mode: "in_folder" };

export function seedAgentChildDemo(api: MockApi, parentId: string, placement: Placement): string {
  const childId = seedConversation(
    api,
    "Check the retry backoff",
    [
      {
        prompt: "Read src/queue.ts and tell me if the retry backoff can overflow.",
        reply: "No. The backoff is capped at 30 seconds before it is doubled, so it stays bounded.",
      },
    ],
    null,
    placement,
  );
  const child = api.server.journal.conversations.get(childId);

  if (!child) {
    throw new Error("mock seed: agent child chat was not created");
  }

  child.startedBy = parentId;

  return childId;
}

const SHOWN = {
  files: [
    { path: "public/hero.png", size: 3412, kind: "image" },
    { path: "docs/img/flow.png", size: 2890, kind: "image" },
    { path: "build/preview.png", size: 20480, kind: "image" },
    { path: "src/components/hero/hero.css", size: 1536, kind: "file" },
  ],
  caption: "The new hero and its styles",
};

const NEXT = {
  recap: "The hero now has a tighter headline and a new image.",
  question: "Should I open a pull request?",
  replies: ["Open the PR", "Not yet"],
};

const ROOT = "/work/markhor/";

function editStep(path: string, added: number, removed: number) {
  return {
    name: "Edit",
    input: JSON.stringify({ file_path: `${ROOT}${path}` }),
    output: "ok",
    facts: { kind: "edit", target: `${ROOT}${path}`, added, removed },
  } as const;
}

/* css is also shown; lockfile has no edit */
function lines(count: number): string[] {
  return Array.from({ length: count }, (_, index) => `line ${index}`);
}

function changedFiles(): DiffFile[] {
  const modified = (path: string, add: number, remove: number): DiffFile =>
    textFile(path, { add: lines(add), remove: lines(remove) });

  return [
    modified("src/components/hero/hero.css", 12, 3),
    modified("src/components/hero/hero.tsx", 84, 21),
    textFile("src/components/hero/hero-art.svg", { add: lines(40), remove: [] }),
    { ...modified("public/hero@2x.png", 0, 0), status: "added", patch: { kind: "binary" } },
    { ...modified("src/old-hero.tsx", 0, 0), status: "deleted" },
    modified("package-lock.json", 6, 6),
  ];
}

/* a file card, then a closing box */
export function seedShowSuggestDemo(api: MockApi, placement: Placement): string {
  const id = seedConversation(
    api,
    "Show files and suggest a next step",
    [
      {
        prompt: "Tighten the hero headline and show me the result.",
        tools: [
          editStep("src/components/hero/hero.tsx", 84, 21),
          editStep("src/components/hero/hero-art.svg", 40, 0),
          editStep("src/components/hero/hero.css", 12, 3),
          {
            name: "mcp__markhor__show_file",
            input: JSON.stringify({ files: SHOWN.files.map((file) => file.path) }),
            output: JSON.stringify(SHOWN),
          },
          { name: "mcp__markhor__next_step", input: "{}", output: JSON.stringify(NEXT) },
        ],
        reply: "I tightened the headline and put the new hero on screen above.",
      },
    ],
    "claude",
    placement,
  );

  countSeededOutput(api.server.journal, id);
  seedDiff(api, id, changedFiles());

  return id;
}

type PageFile = { path: string; size: number; kind: "file" | "image" };

function showFile(files: PageFile[], caption: string) {
  return {
    name: "mcp__markhor__show_file",
    input: JSON.stringify({ files: files.map((file) => file.path) }),
    output: JSON.stringify({ files, caption }),
  };
}

const page = (name: string, size: number): PageFile => ({
  path: `demo/${name}.html`,
  size,
  kind: "file",
});

const image = (path: string, size: number): PageFile => ({ path, size, kind: "image" });

/* three turns, five pages, two images */
export function seedPageDemo(api: MockApi, placement: Placement): string {
  const id = seedConversation(
    api,
    "Orbit toy page",
    [
      {
        prompt: "Build me a small orbit toy I can play with.",
        tools: [
          showFile([page("orbit-toy", 3180), page("gone", 900)], "An orbit toy you can play with"),
        ],
        reply: "The orbit toy is above. Press Play to run it beside the chat.",
      },
      {
        prompt: "Add a pulse counter and a colour mixer, and show the hero image.",
        tools: [
          showFile(
            [
              page("pulse-counter", 2400),
              page("colour-mixer", 2900),
              image("public/hero.png", 3412),
            ],
            "Two more toys and the hero",
          ),
        ],
        reply: "Both toys are on screen, with the hero image.",
      },
      {
        prompt: "Now a tip calculator, and the flow diagram.",
        tools: [
          showFile(
            [page("tip-calculator", 2100), image("docs/img/flow.png", 2890)],
            "The calculator and the flow",
          ),
        ],
        reply: "The tip calculator and the flow diagram are above.",
      },
    ],
    "claude",
    placement,
  );

  countSeededOutput(api.server.journal, id);

  return id;
}
