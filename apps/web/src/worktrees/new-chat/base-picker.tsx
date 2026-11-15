import { useId, useRef, useState, type ReactElement } from "react";

import { BranchIcon, CaretIcon } from "../../art/icon.tsx";
import type { BaseCandidate, BaseList } from "../../contract/git/worktree-base-contract.ts";
import { arrowFocus } from "./base-picker-keys.ts";
import { baseNote, baseSections } from "./base-picker-model.ts";
import "./worktree-new-chat.css";
import "../worktree-fields.css";

function BaseRow(props: {
  base: BaseCandidate;
  picked: boolean;
  onPick(name: string): void;
}): ReactElement {
  const { base } = props;

  return (
    <button
      type="button"
      role="option"
      aria-selected={props.picked}
      className="base-row"
      onClick={() => props.onPick(base.name)}
    >
      <BranchIcon size={13} />
      <span className="base-row-name">{base.name}</span>
      {base.current && <span className="badge badge-blue">current</span>}
      {base.is_default && <span className="badge">default</span>}
      <span className="base-row-commit">{base.commit.slice(0, 7)}</span>
    </button>
  );
}

function BaseOptions(props: {
  list: BaseList;
  value: string | null;
  onPick(name: string): void;
}): ReactElement {
  const [query, setQuery] = useState("");
  const sections = baseSections(props.list, query);

  return (
    <div className="base-list" onKeyDown={arrowFocus}>
      <input
        type="search"
        className="base-search"
        placeholder="Search branches"
        aria-label="Search branches"
        value={query}
        autoComplete="off"
        autoCorrect="off"
        autoCapitalize="none"
        spellCheck={false}
        autoFocus
        onChange={(event) => setQuery(event.target.value)}
      />
      <div role="listbox" aria-label="Branches" className="base-options">
        {sections.map((section) => (
          <div key={section.id} role="group" aria-label={section.title} className="base-group">
            <p className="label">{section.title}</p>
            {section.rows.map((base) => (
              <BaseRow
                key={`${base.kind}:${base.name}`}
                base={base}
                picked={base.name === props.value}
                onPick={props.onPick}
              />
            ))}
          </div>
        ))}
        {sections.length === 0 && <p className="form-hint">No branch matches “{query}”.</p>}
      </div>
    </div>
  );
}

export function BasePicker(props: {
  list: BaseList;
  value: string | null;
  label?: string;
  onChange(name: string): void;
}): ReactElement {
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const labelId = useId();
  const valueId = useId();
  const note = baseNote(props.list);

  function close(): void {
    setOpen(false);
    trigger.current?.focus();
  }

  return (
    <div
      className="form-field base-picker"
      onKeyDown={(event) => {
        if (event.key === "Escape" && open) {
          event.stopPropagation();
          close();
        }
      }}
    >
      <span id={labelId} className="label">
        {props.label ?? "Start from"}
      </span>
      <button
        type="button"
        ref={trigger}
        className="base-value"
        aria-labelledby={`${labelId} ${valueId}`}
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        <BranchIcon size={14} />
        <span id={valueId} className="base-value-name">
          {props.value ?? "Pick a branch"}
        </span>
        <CaretIcon />
      </button>
      {note !== null && <p className="form-hint">{note}</p>}
      {open && (
        <BaseOptions
          list={props.list}
          value={props.value}
          onPick={(name) => {
            props.onChange(name);
            close();
          }}
        />
      )}
    </div>
  );
}
