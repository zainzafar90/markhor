import { relabeled, type EnvironmentSpec } from "./environment-spec.ts";
import type { Pairing } from "./environment-pairing.ts";
import { activePairings, pairingName } from "./pairing-edit.ts";

export type SpecCache = Map<
  string,
  { token: string; base: EnvironmentSpec; spec: EnvironmentSpec }
>;

export function pairingSpecs(
  cache: SpecCache,
  pairings: readonly Pairing[],
  build: (pairing: Pairing) => EnvironmentSpec,
): EnvironmentSpec[] {
  const next: SpecCache = new Map();
  const specs = activePairings(pairings).map((pairing) => {
    const held = cache.get(pairing.url);
    const base = held?.token === pairing.token ? held.base : build(pairing);
    const label = pairingName(pairing);
    const spec =
      held?.base === base && held.spec.ref.label === label ? held.spec : relabeled(base, label);

    next.set(pairing.url, { token: pairing.token, base, spec });
    return spec;
  });

  cache.clear();
  next.forEach((entry, url) => cache.set(url, entry));
  return specs;
}
