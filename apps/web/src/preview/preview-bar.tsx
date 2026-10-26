import { useState, type FormEvent, type ReactElement } from "react";

const ORDER = ["full", "tablet", "phone"] as const;

export type PreviewWidth = (typeof ORDER)[number];

/* widths in px; full fills the pane */
export const WIDTHS: Record<PreviewWidth, number | null> = { full: null, tablet: 820, phone: 390 };

const LABELS: Record<PreviewWidth, string> = { full: "Full", tablet: "Tablet", phone: "Phone" };

function Width(props: { width: PreviewWidth; onWidth(width: PreviewWidth): void }): ReactElement {
  return (
    <div role="group" aria-label="Preview width" className="preview-widths">
      {ORDER.map((each) => (
        <button
          key={each}
          type="button"
          className="button small quiet"
          aria-pressed={each === props.width}
          onClick={() => props.onWidth(each)}
        >
          {LABELS[each]}
        </button>
      ))}
    </div>
  );
}

/* address, then the actions that need a running preview */
export function PreviewBar(props: {
  running: boolean;
  phone: boolean;
  canPopOut: boolean;
  width: PreviewWidth;
  onWidth(width: PreviewWidth): void;
  onGo(address: string): string | null;
  onReload(): void;
  onCopy(): void;
  onOpenInTab(): void;
  onPopOut(): void;
  onClose(): void;
}): ReactElement {
  const [address, setAddress] = useState("");
  const [problem, setProblem] = useState<string | null>(null);

  function submit(event: FormEvent): void {
    event.preventDefault();

    const reason = props.onGo(address);

    setProblem(reason);

    if (reason === null) {
      setAddress("");
    }
  }

  return (
    <div className="preview-bar">
      <form className="preview-address" onSubmit={submit}>
        <input
          className="preview-address-input"
          type="text"
          inputMode="url"
          autoCapitalize="off"
          autoCorrect="off"
          spellCheck={false}
          aria-label="Address"
          aria-invalid={problem !== null}
          placeholder="Port, path or address"
          value={address}
          onChange={(event) => setAddress(event.target.value)}
        />
        <button type="submit" className="button small">
          Go
        </button>
      </form>
      {problem && (
        <p className="preview-problem" role="alert">
          {problem}
        </p>
      )}
      {props.running && (
        <div className="preview-actions">
          <button type="button" className="button small quiet" onClick={props.onReload}>
            Reload
          </button>
          <button type="button" className="button small quiet" onClick={props.onCopy}>
            Copy URL
          </button>
          <button type="button" className="button small quiet" onClick={props.onOpenInTab}>
            {props.phone ? "Open in Safari" : "Open in new tab"}
          </button>
          {props.canPopOut && (
            <button type="button" className="button small quiet" onClick={props.onPopOut}>
              Pop out
            </button>
          )}
          {!props.phone && <Width width={props.width} onWidth={props.onWidth} />}
          <button type="button" className="button small quiet" onClick={props.onClose}>
            Close
          </button>
        </div>
      )}
    </div>
  );
}
