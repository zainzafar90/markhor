import type { PlanSpec } from "./plan-spec.ts";
import type { RunState } from "./run-state.ts";
import { saveState, type BenchPaths } from "./run-store.ts";
import type { RepoRoots } from "./task-repo.ts";
import type { TaskSpec } from "./task-spec.ts";
import type { MarkhorServer } from "./markhor-client.ts";

export type BenchContext = {
  server: MarkhorServer;
  roots: RepoRoots;
  plan: PlanSpec;
  paths: BenchPaths;
  agentOverride: string | null;
  tasks: Map<string, TaskSpec>;
};

/* one owner of a run's state; every change is saved */
export class RunHandle {
  readonly context: BenchContext;
  readonly task: TaskSpec;
  readonly dir: string;
  state: RunState;

  constructor(context: BenchContext, task: TaskSpec, dir: string, state: RunState) {
    this.context = context;
    this.task = task;
    this.dir = dir;
    this.state = state;
  }

  async update(change: (state: RunState) => RunState): Promise<void> {
    const next = { ...change(this.state), updatedAt: new Date().toISOString() };

    await saveState(this.dir, next);
    this.state = next;
  }
}
