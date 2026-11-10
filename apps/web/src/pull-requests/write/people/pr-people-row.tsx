import { useState, type ReactElement } from "react";

export function PrPeopleRow(props: {
  title: string;
  noun: string;
  listId: string;
  have: readonly string[];
  /* asked teams, shown after the people */
  teams?: readonly { slug: string; name: string }[];
  options: readonly string[];
  locked: boolean;
  /* the first focus opens the picker */
  onOpen?(): void;
  onAdd(text: string): Promise<boolean>;
  onRemove(name: string): Promise<boolean>;
}): ReactElement {
  const [text, setText] = useState("");

  async function add(): Promise<void> {
    if (await props.onAdd(text)) {
      setText("");
    }
  }

  return (
    <div className="pr-people-row">
      <h3 className="label">{props.title}</h3>
      <ul className="pr-people-chips">
        {props.have.length + (props.teams?.length ?? 0) === 0 && (
          <li className="panel-muted">None</li>
        )}
        {props.have.map((name) => (
          <li key={name} className="pr-tag">
            {name}
            <button
              type="button"
              className="pr-people-remove"
              aria-label={`Remove ${props.noun} ${name}`}
              disabled={props.locked}
              onClick={() => void props.onRemove(name)}
            >
              ×
            </button>
          </li>
        ))}
        {props.teams?.map((team) => (
          <li key={team.slug} className="pr-tag pr-tag-team" title={team.name}>
            {team.slug}
            <button
              type="button"
              className="pr-people-remove"
              aria-label={`Remove team ${team.slug}`}
              disabled={props.locked}
              onClick={() => void props.onRemove(team.slug)}
            >
              ×
            </button>
          </li>
        ))}
      </ul>
      <form
        className="pr-people-add"
        onSubmit={(event) => {
          event.preventDefault();
          void add();
        }}
      >
        <input
          className="input"
          list={props.listId}
          aria-label={`Add a ${props.noun}`}
          placeholder={`Add a ${props.noun}`}
          maxLength={60}
          value={text}
          disabled={props.locked}
          onFocus={props.onOpen}
          onChange={(event) => setText(event.target.value)}
        />
        <datalist id={props.listId}>
          {props.options.map((name) => (
            <option key={name} value={name} />
          ))}
        </datalist>
        <button
          type="submit"
          className="button small"
          disabled={props.locked || text.trim() === ""}
        >
          Add
        </button>
      </form>
    </div>
  );
}
