import { useEffect } from "react";

const PLAIN = "/favicon.svg";
const ATTENTION = "/favicon-attention.svg";

export function useAttentionFavicon(needsYou: boolean): void {
  useEffect(() => {
    const link = document.querySelector<HTMLLinkElement>('link[rel="icon"]');

    if (!link) {
      console.warn("markhor: index.html has no icon link");
      return;
    }

    link.href = needsYou ? ATTENTION : PLAIN;
  }, [needsYou]);
}
