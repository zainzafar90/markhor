import { useCallback, useEffect, useId, useState, type ReactElement } from "react";

const DEBOUNCE_MS = 250;

export type ProjectFilterState = {
  open: boolean;
  value: string;
  /* the debounced text the server searches */
  query: string;
  setValue(value: string): void;
  toggle(): void;
};

export function useProjectFilter(): ProjectFilterState {
  const [open, setOpen] = useState(false);
  const [value, setValue] = useState("");
  const [query, setQuery] = useState("");

  useEffect(() => {
    const timer = window.setTimeout(() => setQuery(value.trim()), DEBOUNCE_MS);

    return () => window.clearTimeout(timer);
  }, [value]);

  const toggle = useCallback(() => {
    setOpen((current) => {
      if (current) {
        setValue("");
      }

      return !current;
    });
  }, []);

  return { open, value, query: open ? query : "", setValue, toggle };
}

export function ProjectFilter(props: { filter: ProjectFilterState }): ReactElement {
  const id = useId();
  const { filter } = props;

  return (
    <div className="project-filter">
      <label htmlFor={id} className="visually-hidden">
        Filter projects by name
      </label>
      <input
        id={id}
        className="project-filter-input"
        type="search"
        placeholder="Filter projects…"
        autoComplete="off"
        spellCheck={false}
        autoFocus
        value={filter.value}
        onChange={(event) => filter.setValue(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.preventDefault();
            filter.toggle();
          }
        }}
      />
    </div>
  );
}
