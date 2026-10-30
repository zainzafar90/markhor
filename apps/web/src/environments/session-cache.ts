import type { MarkhorApi } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { EnvironmentSpec } from "./environment-spec.ts";

export type Resolved = { base: AppSession; view: AppSession };

type Entry = Resolved;

export function createSessionCache() {
  const entries = new Map<MarkhorApi, Entry>();

  function viewOf(entry: Entry | undefined, spec: EnvironmentSpec): Entry | null {
    if (!entry) {
      return null;
    }

    if (entry.view.environment.label === spec.ref.label) {
      return entry;
    }

    const environment = { ...entry.base.environment, label: spec.ref.label };

    return { base: entry.base, view: { ...entry.base, environment } };
  }

  return {
    resolve(specs: readonly EnvironmentSpec[], make: (spec: EnvironmentSpec) => AppSession) {
      return specs.map((spec): Resolved => {
        const entry = viewOf(entries.get(spec.api), spec) ?? makeEntry(spec, make);

        entries.set(spec.api, entry);
        return entry;
      });
    },
    retire(specs: readonly EnvironmentSpec[]): AppSession[] {
      const live = new Set(specs.map((spec) => spec.api));
      const retired: AppSession[] = [];

      for (const [api, entry] of entries) {
        if (!live.has(api)) {
          retired.push(entry.base);
          entries.delete(api);
        }
      }

      return retired;
    },
    all: (): AppSession[] => [...entries.values()].map((entry) => entry.base),
  };
}

function makeEntry(spec: EnvironmentSpec, make: (spec: EnvironmentSpec) => AppSession): Entry {
  const session = make(spec);

  return { base: session, view: session };
}
