import { useId, useState, type FormEvent, type ReactElement } from "react";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { PairingLink } from "../contract/workspace/device-contract.ts";
import { PairingLinkCard } from "./pairing-link-card.tsx";
import { pairingAddressProblem } from "./pairing-link-url.ts";

type Step = { kind: "closed" } | { kind: "form" } | { kind: "ready"; link: PairingLink };

const DEFAULT_NAME = "New device";

/* the new device is never an owner; the machine promotes it */
export function PairDevicePanel(props: { session: AppSession; address: string }): ReactElement {
  const nameId = useId();
  const addressId = useId();
  const [step, setStep] = useState<Step>({ kind: "closed" });
  const [name, setName] = useState(DEFAULT_NAME);
  const [address, setAddress] = useState(props.address);
  const [pending, setPending] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  async function create(event: FormEvent): Promise<void> {
    event.preventDefault();

    const addressProblem = pairingAddressProblem(address);

    if (addressProblem !== null) {
      setProblem(addressProblem);

      return;
    }

    setPending(true);
    setProblem(null);

    try {
      const link = await apiValue(
        props.session,
        props.session.api.createPairingLink({ name: name.trim() }),
      );

      setStep({ kind: "ready", link });
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    } finally {
      setPending(false);
    }
  }

  if (step.kind === "closed") {
    return (
      <button type="button" className="button small" onClick={() => setStep({ kind: "form" })}>
        Pair a new device
      </button>
    );
  }

  if (step.kind === "ready") {
    return (
      <PairingLinkCard
        link={step.link}
        address={address}
        onRenew={() => setStep({ kind: "form" })}
        onDone={() => setStep({ kind: "closed" })}
      />
    );
  }

  return (
    <form className="pair-new" onSubmit={(event) => void create(event)}>
      <label htmlFor={nameId}>Name for the new device</label>
      <input
        id={nameId}
        value={name}
        maxLength={64}
        autoComplete="off"
        onChange={(event) => setName(event.target.value)}
      />
      <label htmlFor={addressId}>Address the new device will use</label>
      <input
        id={addressId}
        type="url"
        inputMode="url"
        autoComplete="off"
        spellCheck={false}
        value={address}
        onChange={(event) => setAddress(event.target.value)}
      />
      {problem && (
        <p className="form-error" role="alert">
          {problem}
        </p>
      )}
      <div className="pair-link-actions">
        <button
          type="submit"
          className="button small primary"
          disabled={pending || name.trim() === "" || address.trim() === ""}
        >
          Create link
        </button>
        <button
          type="button"
          className="button small quiet"
          onClick={() => setStep({ kind: "closed" })}
        >
          Cancel
        </button>
      </div>
    </form>
  );
}
