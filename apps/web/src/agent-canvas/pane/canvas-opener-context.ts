import { createContext, use } from "react";

/* null outside a chat */
export const CanvasOpenerContext = createContext<(() => void) | null>(null);

export function useCanvasOpener(): (() => void) | null {
  return use(CanvasOpenerContext);
}
