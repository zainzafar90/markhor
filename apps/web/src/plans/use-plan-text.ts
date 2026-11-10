import { useQuery } from "@tanstack/react-query";

import { useAppSession } from "../app/app-context.tsx";
import type { Block } from "../contract/run/block-contract.ts";
import { blobQuery } from "../transcript/store/blob-queries.ts";
import { planSource, readPlan } from "./plan-card-model.ts";

type PlanText =
  | { kind: "ready"; markdown: string; title?: string; cut: boolean }
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "none" };

type ToolBlock = Extract<Block, { kind: "tool" }>;

function titleOf(plan: { title?: string }): { title?: string } {
  return plan.title === undefined ? {} : { title: plan.title };
}

export function usePlanText(block: ToolBlock): PlanText {
  const session = useAppSession();
  const source = planSource(block);
  const blobId = source.kind === "blob" ? source.blobId : "";
  const blob = useQuery({ ...blobQuery(session, blobId), enabled: source.kind === "blob" });

  if (source.kind === "preview") {
    return { kind: "ready", markdown: source.markdown, ...titleOf(source), cut: false };
  }

  if (source.kind === "cut") {
    return { kind: "ready", markdown: source.markdown, cut: true };
  }

  if (source.kind === "none") {
    return { kind: "none" };
  }

  if (blob.isError) {
    return { kind: "failed", message: blob.error.message };
  }

  if (blob.data === undefined) {
    return { kind: "loading" };
  }

  const plan = readPlan(blob.data);

  return plan === null
    ? { kind: "failed", message: "The plan could not be read" }
    : { kind: "ready", markdown: plan.markdown, ...titleOf(plan), cut: false };
}
