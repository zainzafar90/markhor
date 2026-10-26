import { useId, type ReactElement } from "react";

import { Segmented, type SegmentOption } from "../ui/segmented.tsx";
import { invalidProps, ScheduleField, type FieldProps } from "./schedule-field.tsx";
import type { EveryUnit, ScheduleKind } from "./schedule-form.ts";
import { knownTimeZones } from "./schedule-zone.ts";
import { ScheduleWeekdayChips } from "./schedule-weekday-chips.tsx";

const KINDS: readonly SegmentOption<ScheduleKind>[] = [
  { value: "at_time", label: "At a time" },
  { value: "every", label: "Every…" },
  { value: "once", label: "Once" },
];

const UNITS: readonly SegmentOption<EveryUnit>[] = [
  { value: "minutes", label: "Minutes" },
  { value: "hours", label: "Hours" },
];

function OnceFields(props: FieldProps): ReactElement {
  const id = useId();
  const error = props.errors["once"];

  return (
    <ScheduleField id={id} label="Date and time" error={error}>
      <input
        id={id}
        type="datetime-local"
        value={props.form.onceAt}
        onChange={(event) => props.onChange({ onceAt: event.target.value })}
        {...invalidProps(error, id)}
      />
    </ScheduleField>
  );
}

function AtTimeFields(props: FieldProps): ReactElement {
  const id = useId();
  const error = props.errors["time"];

  return (
    <>
      <ScheduleField id={id} label="Time of day" error={error}>
        <input
          id={id}
          type="time"
          value={props.form.time}
          onChange={(event) => props.onChange({ time: event.target.value })}
          {...invalidProps(error, id)}
        />
      </ScheduleField>
      <div className="form-field">
        <span className="schedule-legend">Days</span>
        <ScheduleWeekdayChips
          days={props.form.weekdays}
          onChange={(weekdays) => props.onChange({ weekdays })}
        />
        <p className="form-hint">Choose none to run every day.</p>
      </div>
    </>
  );
}

function EveryFields(props: FieldProps): ReactElement {
  const id = useId();
  const error = props.errors["every"];

  return (
    <ScheduleField id={id} label="Repeat every" error={error} hint="At least 15 minutes.">
      <div className="schedule-every">
        <input
          id={id}
          type="number"
          inputMode="numeric"
          min={1}
          step={1}
          value={props.form.everyAmount}
          onChange={(event) => props.onChange({ everyAmount: event.target.value })}
          {...invalidProps(error, id)}
        />
        <Segmented
          label="Unit"
          options={UNITS}
          value={props.form.everyUnit}
          onChange={(everyUnit) => props.onChange({ everyUnit })}
        />
      </div>
    </ScheduleField>
  );
}

function ZoneField(props: FieldProps): ReactElement {
  const id = useId();
  const listId = useId();
  const error = props.errors["timeZone"];

  return (
    <ScheduleField
      id={id}
      label="Time zone"
      error={error}
      hint="Times above are read in this zone, including across daylight saving."
    >
      <input
        id={id}
        list={listId}
        value={props.form.timeZone}
        autoComplete="off"
        spellCheck={false}
        onChange={(event) => props.onChange({ timeZone: event.target.value })}
        {...invalidProps(error, id)}
      />
      <datalist id={listId}>
        {knownTimeZones().map((zone) => (
          <option key={zone} value={zone} />
        ))}
      </datalist>
    </ScheduleField>
  );
}

export function ScheduleWhenFields(props: FieldProps): ReactElement {
  const { form } = props;

  return (
    <fieldset className="schedule-group">
      <legend className="schedule-legend">When</legend>
      <Segmented
        label="Schedule kind"
        options={KINDS}
        value={form.kind}
        stretch
        onChange={(kind) => props.onChange({ kind })}
      />
      {form.kind === "once" && <OnceFields {...props} />}
      {form.kind === "at_time" && <AtTimeFields {...props} />}
      {form.kind === "every" && <EveryFields {...props} />}
      <ZoneField {...props} />
    </fieldset>
  );
}
