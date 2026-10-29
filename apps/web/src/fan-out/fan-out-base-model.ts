export type BasePick = { scope: string | null; value: string | null };

export type BaseInputs = {
  picked: string | null;
  source: string | null;
  initial: string | null;
  loading: boolean;
  failure: string | null;
};

export type BaseView = {
  value: string | null;
  blocked: string | null;
  notice: string | null;
};

/* null while compare is closed or not a worktree */
export function baseScope(projectId: string | null, active: boolean): string | null {
  return active && projectId !== null ? `${projectId}:worktree` : null;
}

export function syncPick(pick: BasePick, scope: string | null): BasePick {
  return pick.scope === scope ? pick : { scope, value: null };
}

function failureNotice(failure: string, value: string | null): string {
  return `Couldn't load branches (${failure}); new agents start from ${value}`;
}

/* like for like: new agents start where this chat is */
export function baseView(input: BaseInputs): BaseView {
  const value = input.picked ?? input.source ?? input.initial;

  if (input.failure !== null) {
    return value === null
      ? { value, blocked: `Couldn't load branches (${input.failure})`, notice: null }
      : { value, blocked: null, notice: failureNotice(input.failure, value) };
  }

  if (input.loading) {
    return { value: null, blocked: "Reading branches…", notice: null };
  }

  return { value, blocked: value === null ? "No branch to start from" : null, notice: null };
}
