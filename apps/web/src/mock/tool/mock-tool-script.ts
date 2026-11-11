import type { EventBody } from "../../contract/run/event-contract.ts";
import type { ToolFacts } from "../../contract/run/tool-facts-contract.ts";

type Spec = {
  id: string;
  name: string;
  input: string;
  facts: ToolFacts;
  output: string;
  failed?: boolean;
};

const NO_COUNTS = { added: null, removed: null };

function call(spec: Spec): EventBody {
  return {
    type: "run.tool_call",
    data: {
      tool_id: spec.id,
      name: spec.name,
      input_preview: spec.input,
      input_blob_id: null,
      facts: spec.facts,
    },
  };
}

function result(spec: Spec): EventBody {
  return {
    type: "run.tool_result",
    data: {
      tool_id: spec.id,
      is_error: spec.failed === true,
      output_preview: spec.output,
      blob_id: null,
    },
  };
}

const MIX: Spec[] = [
  {
    id: "m1",
    name: "Bash",
    input: '{"command":"pnpm test --filter web","description":"Run the web tests"}',
    facts: {
      kind: "command",
      target: "pnpm test --filter web",
      description: "Run the web tests",
      ...NO_COUNTS,
    },
    output: "Tests  42 passed (42)\nDuration  3.1s",
  },
  {
    id: "m2",
    name: "Read",
    input: '{"file_path":"/Users/me/project/apps/web/src/app.tsx"}',
    facts: { kind: "read", target: "/Users/me/project/apps/web/src/app.tsx", ...NO_COUNTS },
    output: "1\timport { App } from './app';\n2\texport default App;",
  },
  {
    id: "m3",
    name: "Edit",
    input: '{"file_path":"/Users/me/project/apps/web/src/app.tsx"}',
    facts: {
      kind: "edit",
      target: "/Users/me/project/apps/web/src/app.tsx",
      added: 12,
      removed: 3,
    },
    output: "The file has been updated.",
  },
  {
    id: "m4",
    name: "Grep",
    input: '{"pattern":"useQuery"}',
    facts: { kind: "search", target: "useQuery", ...NO_COUNTS },
    output: "src/app.tsx:14\nsrc/cache.ts:3",
  },
  {
    id: "m5",
    name: "WebFetch",
    input: '{"url":"https://example.com/docs/api"}',
    facts: { kind: "web", target: "https://example.com/docs/api", ...NO_COUNTS },
    output: "Example API reference. Endpoints and limits.",
  },
  {
    id: "m6",
    name: "mcp__github__create_issue",
    input: '{"title":"Fold turns","repo":"markhor","labels":["ui"]}',
    facts: { kind: "mcp", target: "github.create_issue", ...NO_COUNTS },
    output: '{"number":42}',
  },
  {
    id: "m7",
    name: "Task",
    input: '{"description":"review","prompt":"Review the diff"}',
    facts: { kind: "agent", target: "review", ...NO_COUNTS },
    output: "No findings.",
  },
  {
    id: "m8",
    name: "Read",
    input: '{"file_path":"public/hero.png"}',
    facts: { kind: "read", target: "public/hero.png", ...NO_COUNTS },
    output: "[image: public/hero.png]",
  },
  {
    id: "m9",
    name: "Bash",
    input: '{"command":"pnpm dev","description":"Start the dev server","run_in_background":true}',
    facts: {
      kind: "command",
      target: "pnpm dev",
      description: "Start the dev server",
      background: true,
      ...NO_COUNTS,
    },
    output:
      "Command running in background with ID: bg1. Output is being written to: /tmp/bg1.output",
  },
  {
    id: "m10",
    name: "TaskStop",
    input: '{"task_id":"bg1"}',
    facts: { kind: "other", target: null, stops: "bg1", ...NO_COUNTS },
    output: "Stopped task bg1",
  },
];

const BAD: Spec = {
  id: "b1",
  name: "Bash",
  input: '{"command":"pnpm lint"}',
  facts: { kind: "command", target: "pnpm lint", ...NO_COUNTS },
  output: "src/app.tsx:9 error no-unused-vars\nExit code 1",
  failed: true,
};

const MANY = 200;

function bulk(): Spec[] {
  return Array.from({ length: MANY }, (_, index) => ({
    id: `x${index}`,
    name: "Bash",
    input: `{"command":"echo step ${index}"}`,
    facts: { kind: "command", target: `echo step ${index}`, ...NO_COUNTS },
    output: `step ${index}`,
  }));
}

function steps(specs: readonly Spec[]): EventBody[] {
  return specs.flatMap((spec) => [call(spec), result(spec)]);
}

/* /mix, /bg, /bad and /tools200 scripts */
export function toolKindSteps(text: string): EventBody[] {
  return [
    ...(text.includes("/mix") ? steps(MIX) : []),
    ...(text.includes("/bg") ? steps(MIX.filter((spec) => spec.id === "m9")) : []),
    ...(text.includes("/bad") ? steps([BAD]) : []),
    ...(text.includes("/tools200") ? steps(bulk()) : []),
  ];
}
