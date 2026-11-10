import { useEffect, useState, type ReactElement } from "react";

import { formatBytes } from "../../attachments/attachment-limits.ts";

const SIZES = [48, 32, 20, 14] as const;
const LINES = [
  "The quick brown fox jumps over the lazy dog",
  "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
  "abcdefghijklmnopqrstuvwxyz 0123456789",
  "!?&@#%$*()[]{}<>/\\|",
] as const;

type Loaded = { blob: Blob; family: string } | "failed";

let counter = 0;

/* face is removed from the page on unmount */
function useFontFace(blob: Blob): Loaded | null {
  const [loaded, setLoaded] = useState<Loaded | null>(null);

  useEffect(() => {
    let live = true;
    counter += 1;
    const family = `mk-preview-${counter}`;
    let face: FontFace | null = null;

    void blob
      .arrayBuffer()
      .then((bytes) => new FontFace(family, bytes).load())
      .then((ready) => {
        if (live) {
          face = ready;
          document.fonts.add(ready);
          setLoaded({ blob, family });
        }
      })
      .catch(() => {
        if (live) {
          setLoaded("failed");
        }
      });

    return () => {
      live = false;

      if (face !== null) {
        document.fonts.delete(face);
      }
    };
  }, [blob]);

  if (loaded === "failed") {
    return loaded;
  }

  return loaded !== null && loaded.blob === blob ? loaded : null;
}

export function FontSpecimen(props: { blob: Blob }): ReactElement {
  const loaded = useFontFace(props.blob);

  if (loaded === "failed") {
    return (
      <p className="form-error" role="alert">
        That font could not be read.
      </p>
    );
  }

  return (
    <>
      <p className="panel-muted file-viewer-note tabular">{formatBytes(props.blob.size)}</p>
      <div className="file-preview-stage" aria-busy={loaded === null}>
        {loaded === null ? (
          <p className="modal-text">Loading…</p>
        ) : (
          <div className="file-font-specimen" style={{ fontFamily: `"${loaded.family}"` }}>
            {SIZES.map((size, index) => (
              <p key={size} style={{ fontSize: size }}>
                {LINES[index]}
              </p>
            ))}
          </div>
        )}
      </div>
    </>
  );
}
