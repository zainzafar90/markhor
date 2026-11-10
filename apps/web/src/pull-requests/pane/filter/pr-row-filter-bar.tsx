import type { ReactElement } from "react";

import { SelectField } from "../../../ui/select-field.tsx";
import type { PrRowFilter } from "./pr-row-filter.ts";

const ANY_AUTHOR = "";

export function PrRowFilterBar(props: {
  filter: PrRowFilter;
  authors: readonly string[];
  onChange(filter: PrRowFilter): void;
}): ReactElement {
  const { filter } = props;
  const choices = [
    { value: ANY_AUTHOR, label: "Any author" },
    ...props.authors.map((name) => ({ value: name, label: name })),
  ];

  return (
    <div className="pr-filter" role="group" aria-label="Author and reference filters">
      <SelectField
        label="Author"
        compact
        choices={choices}
        value={filter.author ?? ANY_AUTHOR}
        onChange={(value) =>
          props.onChange({ ...filter, author: value === ANY_AUTHOR ? null : value })
        }
      />
      <input
        type="search"
        className="input"
        aria-label="Filter by number or branch"
        placeholder="#123 or branch"
        value={filter.reference}
        onChange={(event) => props.onChange({ ...filter, reference: event.target.value })}
      />
    </div>
  );
}
