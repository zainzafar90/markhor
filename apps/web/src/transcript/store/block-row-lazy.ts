import { lazyPane } from "../../ui/lazy-pane.tsx";
export const PlanCard = lazyPane(
  () => import("../../plans/plan-card.tsx"),
  (module) => module.PlanCard,
);
export const ApprovalCard = lazyPane(
  () => import("../../approvals/approval-card.tsx"),
  (module) => module.ApprovalCard,
);
export const QuestionCard = lazyPane(
  () => import("../../questions/question-card.tsx"),
  (module) => module.QuestionCard,
);
export const ReadAloudButton = lazyPane(
  () => import("../../voice/voice-read-aloud-button.tsx"),
  (module) => module.ReadAloudButton,
);
