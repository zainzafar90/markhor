export type StepCounts = {
  command: number;
  files: number;
  blind: number;
  editing: number;
  read: number;
  search: number;
  fetch: number;
  agents: number;
  todo: number;
  other: number;
  thoughts: number;
  failed: number;
};

function plural(count: number, one: string, many: string): string {
  return `${count} ${count === 1 ? one : many}`;
}

function usedTools(count: number): string {
  return count === 1 ? "used a tool" : `used ${count} tools`;
}

function thoughtPhrase(count: number): string {
  return count === 1 ? "thought process" : `thought ${count} times`;
}

function workParts(counts: StepCounts): string[] {
  const live = counts.editing > 0;
  const parts: Array<[number, string]> = [
    [counts.command, `ran ${plural(counts.command, "command", "commands")}`],
    [counts.files, `${live ? "editing" : "edited"} ${plural(counts.files, "file", "files")}`],
    [counts.blind, `${live ? "making" : "made"} ${plural(counts.blind, "edit", "edits")}`],
    [counts.read, `read ${plural(counts.read, "file", "files")}`],
    [counts.search, `searched ${plural(counts.search, "time", "times")}`],
    [counts.fetch, `fetched ${plural(counts.fetch, "page", "pages")}`],
    [counts.agents, `started ${plural(counts.agents, "agent", "agents")}`],
    [counts.todo, "updated todos"],
    [counts.other, usedTools(counts.other)],
  ];

  return parts.filter(([count]) => count > 0).map(([, text]) => text);
}

/* counts in words, commas between, failures last */
export function stepSentence(counts: StepCounts): string {
  const work = workParts(counts);
  const lead = work.length === 0 && counts.thoughts > 0 ? [thoughtPhrase(counts.thoughts)] : work;
  const failed = counts.failed > 0 ? [`${counts.failed} failed`] : [];
  const text = [...lead, ...failed].join(", ");

  return text.charAt(0).toUpperCase() + text.slice(1);
}
