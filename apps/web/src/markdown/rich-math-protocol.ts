import { renderTex, type MathResult } from "./rich-math-engine.ts";

export type MathRequest = { id: number; tex: string; display: boolean };

export type MathResponse = { id: number; result: MathResult } | { id: number; failed: string };

/* a bad formula is a result; an engine bug is a failed answer */
export function answerMathRequest(request: MathRequest): MathResponse {
  try {
    return { id: request.id, result: renderTex(request.tex, request.display) };
  } catch (error) {
    return { id: request.id, failed: error instanceof Error ? error.message : String(error) };
  }
}
