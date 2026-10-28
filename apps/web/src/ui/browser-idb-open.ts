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

/* absent holds nothing; blocked may hold data */
export type IdbAccess<P> =
  | { kind: "open"; port: P }
  | { kind: "absent" }
  | { kind: "blocked"; reason: string };

export async function accessIdb<P>(
  options: Omit<IdbOpen<P>, "unavailable">,
): Promise<IdbAccess<P>> {
  if (options.factory === undefined) {
    return { kind: "absent" };
  }

  let reason = "unavailable";
  const port = await openIdb({
    ...options,
    unavailable(why) {
      reason = why instanceof Error ? why.message : String(why);
      return null;
    },
  });

  return port === null ? { kind: "blocked", reason } : { kind: "open", port };
}
