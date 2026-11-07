/* one promise per chunk; a failure may retry */
export function loadOnce<Module>(load: () => Promise<Module>): () => Promise<Module> {
  let pending: Promise<Module> | null = null;

  return () => {
    pending ??= load().catch((error: unknown) => {
      pending = null;
      throw error;
    });

    return pending;
  };
}
