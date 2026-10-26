export type ReaderGate = {
  waitFor(closed: Promise<boolean>): void;
  run(ready: () => void, failed: (error: unknown) => void): void;
};

export function createReaderGate(): ReaderGate {
  let closing: Promise<boolean> | null = null;

  function run(ready: () => void, failed: (error: unknown) => void): void {
    const pending = closing;

    if (pending === null) {
      ready();
      return;
    }

    pending.then(
      (closed) => {
        if (closing !== null && closing !== pending) {
          run(ready, failed);
          return;
        }

        closing = null;

        if (closed) {
          ready();
        } else {
          failed(new Error("Microphone could not close"));
        }
      },
      (error: unknown) => {
        if (closing !== null && closing !== pending) {
          run(ready, failed);
          return;
        }

        closing = null;
        failed(error);
      },
    );
  }

  return {
    waitFor(closed) {
      closing =
        closing === null
          ? closed
          : Promise.all([closing, closed]).then((all) => all.every(Boolean));
    },
    run,
  };
}
