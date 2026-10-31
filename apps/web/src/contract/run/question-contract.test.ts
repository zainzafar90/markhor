import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readEvent } from "./event-contract.ts";
import { readQuestionAnswerBody } from "./question-contract.ts";

const FIXTURE_DIR = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function loadFixture(file: string): unknown {
  return JSON.parse(readFileSync(new URL(file, FIXTURE_DIR), "utf8"));
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

test("question readers reject values outside the contract", () => {
  const answered = loadFixture("event-run-question-answered.json");
  const body = loadFixture("question-answer.json");
  assert.ok(isObject(answered) && isObject(answered["data"]) && isObject(body));

  const pending = { ...answered, data: { ...answered["data"], status: "pending" } };
  assert.equal(parseWith(readEvent, pending).ok, false);
  assert.equal(parseWith(readQuestionAnswerBody, { ...body, action: "maybe" }).ok, false);
  assert.equal(
    parseWith(readQuestionAnswerBody, {
      ...body,
      answers: [{ question_id: "q1", labels: [1], other: null }],
    }).ok,
    false,
  );
  assert.deepEqual(readQuestionAnswerBody({ action: "skip", answers: [] }), {
    action: "skip",
    answers: [],
  });
});
