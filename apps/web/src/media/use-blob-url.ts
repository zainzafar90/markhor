import { useEffect, useState } from "react";

/* object url is revoked on change or unmount */
export function useBlobUrl(blob: Blob | undefined): string | null {
  const [held, setHeld] = useState<{ blob: Blob; url: string } | null>(null);

  useEffect(() => {
    if (blob === undefined) {
      return;
    }

    let url: string | null = null;
    let live = true;

    queueMicrotask(() => {
      if (live) {
        url = URL.createObjectURL(blob);
        setHeld({ blob, url });
      }
    });

    return () => {
      live = false;

      if (url !== null) {
        URL.revokeObjectURL(url);
      }
    };
  }, [blob]);

  return held !== null && held.blob === blob ? held.url : null;
}
