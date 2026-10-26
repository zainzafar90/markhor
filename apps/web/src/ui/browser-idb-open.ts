const OPEN_TIMEOUT_MS = 2_000;

type OpenRequest = EventTarget & { result: IDBDatabase; error: DOMException | null };

export type IdbOpen<P> = {
  factory: { open(name: string, version: number): OpenRequest } | undefined;
  name: string;
  version: number;
  upgrade(db: IDBDatabase): void;
  portFor(db: IDBDatabase): P;
  /* logs why, so the caller can name what is lost */
  unavailable(reason: unknown): null;
};

/* null when missing, refused or slow; never throws or hangs */
export function openIdb<P>(options: IdbOpen<P>): Promise<P | null> {
  const { factory, unavailable } = options;

  if (factory === undefined) {
    return Promise.resolve(unavailable("indexedDB is undefined"));
  }

  return new Promise((resolve) => {
    const timer = setTimeout(() => resolve(unavailable("open timed out")), OPEN_TIMEOUT_MS);
    const settle = (port: P | null): void => {
      clearTimeout(timer);
      resolve(port);
    };

    try {
      const open = factory.open(options.name, options.version);

      open.addEventListener("upgradeneeded", () => options.upgrade(open.result));
      open.addEventListener("success", () => {
        open.result.addEventListener("versionchange", () => open.result.close());
        settle(options.portFor(open.result));
      });
      open.addEventListener("error", () => settle(unavailable(open.error)));
    } catch (error) {
      settle(unavailable(error));
    }
  });
}
