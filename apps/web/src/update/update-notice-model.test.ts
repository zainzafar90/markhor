import assert from "node:assert/strict";
import { test } from "node:test";

import type { UpdateStatus } from "../contract/workspace/update-contract.ts";
import { readUpdateStatus } from "../contract/workspace/update-contract.ts";
import { displayVersion, noticeView } from "./update-notice-model.ts";

const LATEST = "v0.1.0-742-g9c1d2e3f";

const available: UpdateStatus = {
  current: "v0.1.0-719-g47275f2d",
  release: {
    kind: "available",
    latest: LATEST,
    notes_url: `https://github.com/zainzafar90/markhor-releases/releases/tag/${LATEST}`,
    checked_at_unix: 1,
  },
  install: { kind: "idle" },
  can_install: true,
};

test("a newer release shows until Later hides that version", () => {
  const view = noticeView(available, null);

  assert.equal(view?.kind, "available");
  assert.equal(view?.kind === "available" && view.version, "v0.1.0-742");
  assert.equal(noticeView(available, `later:${LATEST}`), null);
  assert.equal(noticeView(available, "later:v0.1.0-700-gabcdef12")?.kind, "available");
});

test("source builds and up-to-date servers show nothing", () => {
  assert.equal(
    noticeView(
      { ...available, current: null, release: { kind: "source_build" }, can_install: false },
      null,
    ),
    null,
  );
  assert.equal(
    noticeView(
      { ...available, release: { kind: "up_to_date", latest: LATEST, checked_at_unix: 1 } },
      null,
    ),
    null,
  );
  assert.equal(noticeView(undefined, null), null);
});

test("an update in progress always shows, even after Later", () => {
  const restarting: UpdateStatus = {
    ...available,
    install: { kind: "restarting", target: LATEST },
  };

  assert.equal(noticeView(restarting, `later:${LATEST}`)?.kind, "restarting");
});

test("non-owners see the release without an Update button", () => {
  const view = noticeView({ ...available, can_install: false }, null);

  assert.equal(view?.kind === "available" && view.canInstall, false);
});

test("only plain tags lose their hash", () => {
  assert.equal(displayVersion("v0.2.0"), "v0.2.0");
  assert.equal(displayVersion(LATEST), "v0.1.0-742");
});

test("the server's status reads, and a non-http notes link is refused", () => {
  const wire = { ...available, release: { ...available.release } };

  assert.deepEqual(readUpdateStatus(JSON.parse(JSON.stringify(wire))), available);
  assert.throws(() =>
    readUpdateStatus({ ...wire, release: { ...wire.release, notes_url: "javascript:alert(1)" } }),
  );
});
