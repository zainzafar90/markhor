import { createContext, useContext } from "react";

export type PreviewOpener = (address: string) => void;

export const PreviewOpenerContext = createContext<PreviewOpener | null>(null);

export function usePreviewOpener(): PreviewOpener | null {
  return useContext(PreviewOpenerContext);
}
