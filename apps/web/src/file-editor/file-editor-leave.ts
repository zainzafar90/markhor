/* the one open editor */
type Holder = {
  dirty(): boolean;
  /* true: go ahead; false: keep editing */
  ask(): Promise<boolean>;
};

let holder: Holder | null = null;

export function holdLeave(next: Holder): () => void {
  holder = next;

  return () => {
    if (holder === next) {
      holder = null;
    }
  };
}

export async function askToLeave(): Promise<boolean> {
  if (holder === null || !holder.dirty()) {
    return true;
  }

  return holder.ask();
}
