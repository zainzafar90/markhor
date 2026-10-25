/* rows can still grow while measured */
const CENTRE_TRIES = 12;

export function createFindCentering(): {
  sync(token: number | null): void;
  offset(token: number, delta: number | null): number | null;
} {
  let centring: number | null = null;
  let handled: number | null = null;
  let tries = 0;

  return {
    sync(token) {
      if (token !== handled) {
        handled = token;
        centring = token;
        tries = 0;
      }
    },
    offset(token, delta) {
      if (centring !== token) {
        return null;
      }

      if (delta === null || tries >= CENTRE_TRIES) {
        centring = null;
        return null;
      }

      tries += 1;

      return delta;
    },
  };
}
