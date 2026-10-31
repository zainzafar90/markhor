import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentQuestion } from "../contract/run/question-contract.ts";
import { questionCardView } from "./question-card-state.ts";
import {
  answerBody,
  canSubmit,
  entryOf,
  optionForKey,
  pickOption,
  setOther,
  type QuestionDraft,
} from "./question-draft.ts";

const single: AgentQuestion = {
  id: "runner",
  header: "Runner",
  question: "Which runner?",
  options: [
    { label: "Vitest", description: "Fast" },
    { label: "Node test", description: "Built in" },
  ],
  multi_select: false,
  allow_other: true,
};

const multi: AgentQuestion = {
  id: "checks",
  header: "Checks",
  question: "Which checks?",
  options: [
    { label: "Types", description: "" },
    { label: "Lint", description: "" },
  ],
  multi_select: true,
  allow_other: false,
};

const freeText: AgentQuestion = {
  id: "name",
  header: "Name",
  question: "Branch name?",
  options: [],
  multi_select: false,
  allow_other: false,
};

test("single select keeps one option; multi select toggles", () => {
  let draft: QuestionDraft = {};

  draft = pickOption(draft, single, "Vitest");
  draft = pickOption(draft, single, "Node test");
  assert.deepEqual(entryOf(draft, "runner").labels, ["Node test"]);

  draft = pickOption(draft, multi, "Types");
  draft = pickOption(draft, multi, "Lint");
  draft = pickOption(draft, multi, "Types");
  assert.deepEqual(entryOf(draft, "checks").labels, ["Lint"]);
});

test("submit is enabled only when every question is answered", () => {
  const questions = [single, multi];
  let draft: QuestionDraft = pickOption({}, single, "Vitest");

  assert.equal(canSubmit(questions, draft), false);
  draft = pickOption(draft, multi, "Lint");
  assert.equal(canSubmit(questions, draft), true);
  draft = pickOption(draft, multi, "Lint");
  assert.equal(canSubmit(questions, draft), false);
});

test("other text answers a question and replaces a single pick", () => {
  let draft = pickOption({}, single, "Vitest");

  draft = setOther(draft, single, "  Jest  ");
  assert.deepEqual(entryOf(draft, "runner"), { labels: [], other: "  Jest  " });
  assert.equal(canSubmit([single], draft), true);
  assert.equal(canSubmit([single], setOther(draft, single, "   ")), false);
  assert.deepEqual(answerBody([single], draft), {
    action: "answer",
    answers: [{ question_id: "runner", labels: [], other: "Jest" }],
  });
});

test("a question with no options takes free text even without allow_other", () => {
  assert.equal(canSubmit([freeText], {}), false);
  assert.equal(canSubmit([freeText], setOther({}, freeText, "feat/cards")), true);
});

test("other text is ignored where the question does not allow it", () => {
  const draft = setOther(pickOption({}, multi, "Types"), multi, "Format");

  assert.deepEqual(answerBody([multi], draft).answers, [
    { question_id: "checks", labels: ["Types"], other: null },
  ]);
});

test("number keys pick options numbered across the card", () => {
  const questions = [single, multi];

  assert.deepEqual(optionForKey(questions, "2"), { question: single, label: "Node test" });
  assert.deepEqual(optionForKey(questions, "3"), { question: multi, label: "Types" });
  assert.equal(optionForKey(questions, "5"), null);
  assert.equal(optionForKey(questions, "0"), null);
  assert.equal(optionForKey(questions, "a"), null);
});

test("the card shows the server's status over its own answer", () => {
  const answers = [{ question_id: "runner", labels: ["Vitest"], other: null }];

  assert.equal(
    questionCardView({ status: "pending", answers: [] }, { kind: "idle" }).kind,
    "pending",
  );
  assert.deepEqual(
    questionCardView(
      { status: "pending", answers: [] },
      { kind: "answered", status: "skipped", answers: [] },
    ),
    { kind: "resolved", status: "skipped", label: "Skipped", answers: [] },
  );
  assert.deepEqual(
    questionCardView(
      { status: "expired", answers: [] },
      { kind: "answered", status: "answered", answers },
    ),
    { kind: "resolved", status: "expired", label: "Expired (run ended)", answers: [] },
  );
  assert.deepEqual(questionCardView({ status: "answered", answers }, { kind: "idle" }), {
    kind: "resolved",
    status: "answered",
    label: "Answered",
    answers,
  });
});
