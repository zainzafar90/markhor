import { lazy } from "react";

export const PlanCard = lazy(() =>
  import("../../plans/plan-card.tsx").then((module) => ({ default: module.PlanCard })),
);
export const ApprovalCard = lazy(() =>
  import("../../approvals/approval-card.tsx").then((module) => ({ default: module.ApprovalCard })),
);
export const QuestionCard = lazy(() =>
  import("../../questions/question-card.tsx").then((module) => ({ default: module.QuestionCard })),
);
export const ReadAloudButton = lazy(() =>
  import("../../voice/voice-read-aloud-button.tsx").then((module) => ({
    default: module.ReadAloudButton,
  })),
);
