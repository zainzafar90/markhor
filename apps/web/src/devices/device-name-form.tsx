import { useId, useState, type FormEvent, type ReactElement } from "react";

const NAME_MAX = 64;

export function DeviceNameForm(props: {
  name: string;
  busy: boolean;
  onSave(name: string): Promise<boolean>;
  onCancel(): void;
}): ReactElement {
  const id = useId();
  const [name, setName] = useState(props.name);
  const trimmed = name.trim();
  const unchanged = trimmed === props.name;

  async function submit(event: FormEvent): Promise<void> {
    event.preventDefault();

    if (await props.onSave(trimmed)) {
      props.onCancel();
    }
  }

  return (
    <form className="device-edit" onSubmit={(event) => void submit(event)}>
      <label htmlFor={id} className="device-edit-label">
        Name
      </label>
      <input
        id={id}
        value={name}
        maxLength={NAME_MAX}
        autoComplete="off"
        spellCheck={false}
        autoFocus
        onChange={(event) => setName(event.target.value)}
      />
      <button
        type="submit"
        className="button small primary"
        disabled={props.busy || trimmed === "" || unchanged}
      >
        Save
      </button>
      <button type="button" className="button small quiet" onClick={props.onCancel}>
        Cancel
      </button>
    </form>
  );
}
