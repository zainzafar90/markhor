import type { MockApi } from "./mock-api.ts";
import { countSeededOutput } from "./mock-summary.ts";
import { seedConversation } from "./mock-seed.ts";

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

/* a file card, then a closing box */
export function seedShowSuggestDemo(api: MockApi, placement: Placement): string {
  const id = seedConversation(
    api,
    "Show files and suggest a next step",
    [
      {
        prompt: "Tighten the hero headline and show me the result.",
        tools: [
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

  return id;
}

const PAGE_SHOWN = {
  files: [
    { path: "demo/orbit-toy.html", size: 3180, kind: "file" },
    { path: "demo/gone.html", size: 900, kind: "file" },
  ],
  caption: "An orbit toy you can play with",
};

/* one page plays; one is gone */
export function seedPageDemo(api: MockApi, placement: Placement): string {
  const id = seedConversation(
    api,
    "Orbit toy page",
    [
      {
        prompt: "Build me a small orbit toy I can play with.",
        tools: [
          {
            name: "mcp__markhor__show_file",
            input: JSON.stringify({ files: PAGE_SHOWN.files.map((file) => file.path) }),
            output: JSON.stringify(PAGE_SHOWN),
          },
        ],
        reply: "The orbit toy is above. Press Play to run it beside the chat.",
      },
    ],
    "claude",
    placement,
  );

  countSeededOutput(api.server.journal, id);

  return id;
}
