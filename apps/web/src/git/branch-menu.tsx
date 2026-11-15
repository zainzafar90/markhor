import { useQuery } from "@tanstack/react-query";
import { useId, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { gitBranchesQuery } from "./git-queries.ts";

/* Git refuses dirty switches and says why */
export function BranchMenu(props: {
  conversationId: string;
  current: string | null;
  disabled: boolean;
  startOpen?: boolean;
  onSwitch(name: string): void;
  onCreate(name: string): void;
}): ReactElement {
  const session = useAppSession();
  const searchId = useId();
  const newId = useId();
  const [open, setOpen] = useState(props.startOpen ?? false);
  const [q, setQ] = useState("");
  const [name, setName] = useState("");
  const list = useQuery({ ...gitBranchesQuery(session, props.conversationId, q), enabled: open });

  return (
    <div className="branch-menu">
      <button
        type="button"
        className="button branch-trigger"
        aria-expanded={open}
        disabled={props.disabled}
        onClick={() => setOpen(!open)}
      >
        Branch
      </button>
      {open && (
        <div className="branch-pop" role="group" aria-label="Branches">
          <label htmlFor={searchId} className="visually-hidden">
            Search branches
          </label>
          <input
            id={searchId}
            type="search"
            placeholder="Search branches"
            autoComplete="off"
            autoCorrect="off"
            autoCapitalize="none"
            spellCheck={false}
            value={q}
            onChange={(event) => setQ(event.target.value)}
          />
          <ul className="branch-list">
            {list.data?.branches.map((branch) => (
              <li key={branch}>
                <button
                  type="button"
                  className="branch-item"
                  aria-current={branch === props.current}
                  onClick={() => {
                    setOpen(false);
                    props.onSwitch(branch);
                  }}
                >
                  {branch}
                </button>
              </li>
            ))}
          </ul>
          {list.isPending && <p className="panel-muted">Reading branches…</p>}
          {list.error && <p className="panel-muted">{list.error.message}</p>}
          {list.data?.truncated && <p className="panel-muted">Showing the first 200.</p>}
          <form
            className="branch-new"
            onSubmit={(event) => {
              event.preventDefault();
              setOpen(false);
              props.onCreate(name.trim());
              setName("");
            }}
          >
            <label htmlFor={newId} className="visually-hidden">
              New branch name
            </label>
            <input
              id={newId}
              value={name}
              placeholder="New branch name"
              autoComplete="off"
              autoCorrect="off"
              autoCapitalize="none"
              spellCheck={false}
              onChange={(event) => setName(event.target.value)}
            />
            <button type="submit" className="button" disabled={name.trim() === ""}>
              New branch
            </button>
          </form>
        </div>
      )}
    </div>
  );
}
