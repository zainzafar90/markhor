import assert from "node:assert/strict";
import { test } from "node:test";

import { createAppSession, type AppSession } from "../app/app-session.ts";
import { createMockApi } from "../mock/mock-api.ts";
import { manualClock, memoryStorage } from "../send/send-test-kit.ts";
import { relabeled, type EnvironmentSpec } from "./environment-spec.ts";
import { createSessionCache } from "./session-cache.ts";

function specFor(key: string, label: string): EnvironmentSpec {
  return {
    ref: { key, label, current: false },
    api: createMockApi({ stepDelayMs: 1 }),
    storage: memoryStorage(),
    snapshots: undefined,
  };
}

function maker() {
  const made: AppSession[] = [];

  return {
    made,
    make(spec: EnvironmentSpec): AppSession {
      const session = createAppSession({
        environment: spec.ref,
        api: spec.api,
        storage: spec.storage,
        clock: manualClock(),
        onConversationsChanged: () => undefined,
        onUnauthorized: () => undefined,
      });

      made.push(session);
      return session;
    },
  };
}

test("renaming a server shows the new label on the same live session", () => {
  const cache = createSessionCache();
  const { make, made } = maker();
  const spec = specFor("https://mac:1", "mac");
  const [before] = cache.resolve([spec], make);
  const [after] = cache.resolve([relabeled(spec, "Work Mac")], make);

  assert.equal(made.length, 1);
  assert.equal(before?.base, after?.base);
  assert.equal(before?.view.environment.label, "mac");
  assert.equal(after?.view.environment.label, "Work Mac");
  assert.equal(after?.view.outbox, before?.base.outbox);
});

test("an unchanged spec gives back the very same session object", () => {
  const cache = createSessionCache();
  const { make } = maker();
  const spec = specFor("https://mac:1", "mac");

  assert.equal(cache.resolve([spec], make)[0]?.view, cache.resolve([spec], make)[0]?.view);
});

test("sessions whose connection left the list are handed back once, then forgotten", () => {
  const cache = createSessionCache();
  const { make } = maker();
  const keep = specFor("https://vps:1", "vps");
  const drop = specFor("https://mac:1", "mac");
  const [, dropped] = cache.resolve([keep, drop], make);

  cache.resolve([keep], make);

  assert.deepEqual(cache.retire([keep]), [dropped?.base]);
  assert.deepEqual(cache.retire([keep]), []);
});
