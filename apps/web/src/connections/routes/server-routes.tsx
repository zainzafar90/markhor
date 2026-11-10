import { useId, useState, type FormEvent, type ReactElement } from "react";

import type { Pairing } from "../../environments/environment-pairing.ts";
import type { RouteControls } from "../../environments/environments-context.tsx";
import { activeRoute, extraRoutes } from "../../environments/routes/pairing-routes.ts";

function RouteItem(props: {
  route: string;
  active: boolean;
  /* the saved address cannot be moved or removed */
  extra: { first: boolean; last: boolean } | null;
  onMove(delta: -1 | 1): void;
  onRemove(): void;
}): ReactElement {
  const { extra } = props;

  return (
    <li className="server-route">
      <span className="server-address">{props.route}</span>
      {props.active && <span className="state-pill">In use</span>}
      {extra && (
        <span className="server-route-actions">
          <button
            type="button"
            className="button small quiet"
            disabled={extra.first}
            aria-label={`Move ${props.route} up`}
            onClick={() => props.onMove(-1)}
          >
            Up
          </button>
          <button
            type="button"
            className="button small quiet"
            disabled={extra.last}
            aria-label={`Move ${props.route} down`}
            onClick={() => props.onMove(1)}
          >
            Down
          </button>
          <button
            type="button"
            className="button small quiet"
            aria-label={`Remove ${props.route}`}
            onClick={props.onRemove}
          >
            Remove
          </button>
        </span>
      )}
    </li>
  );
}

function AddRouteForm(props: { onAdd(text: string): string | null }): ReactElement {
  const id = useId();
  const [text, setText] = useState("");
  const [problem, setProblem] = useState<string | null>(null);

  function submit(event: FormEvent): void {
    event.preventDefault();

    const result = props.onAdd(text);

    setProblem(result);

    if (result === null) {
      setText("");
    }
  }

  return (
    <form className="server-route-add" onSubmit={submit}>
      <label htmlFor={id}>Another address for this server</label>
      <input
        id={id}
        className="settings-input"
        type="url"
        inputMode="url"
        autoComplete="off"
        spellCheck={false}
        placeholder="http://100.64.0.2:7420"
        value={text}
        aria-invalid={problem !== null}
        onChange={(event) => setText(event.target.value)}
      />
      {problem && (
        <p className="form-error" role="alert">
          {problem}
        </p>
      )}
      <div>
        <button type="submit" className="button small" disabled={text.trim() === ""}>
          Add address
        </button>
      </div>
    </form>
  );
}

export function ServerRoutes(props: { pairing: Pairing; routes: RouteControls }): ReactElement {
  const { pairing, routes } = props;
  const extras = extraRoutes(pairing);
  const active = activeRoute(pairing);

  return (
    <details className="server-settings">
      <summary>Addresses</summary>
      <p className="settings-note">
        Tried in this order when the one in use can&apos;t be reached. The same token is sent to
        each, so add only addresses of this server.
      </p>
      <ul className="server-routes">
        <RouteItem
          route={pairing.url}
          active={active === pairing.url}
          extra={null}
          onMove={() => undefined}
          onRemove={() => undefined}
        />
        {extras.map((route, index) => (
          <RouteItem
            key={route}
            route={route}
            active={active === route}
            extra={{ first: index === 0, last: index === extras.length - 1 }}
            onMove={(delta) => routes.move(pairing.url, route, delta)}
            onRemove={() => routes.remove(pairing.url, route)}
          />
        ))}
      </ul>
      <AddRouteForm onAdd={(text) => routes.add(pairing.url, text)} />
    </details>
  );
}
