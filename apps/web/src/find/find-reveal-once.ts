/* one reveal per step */
export function shouldReveal(done: number | null, token: number): boolean {
  return done !== token;
}
