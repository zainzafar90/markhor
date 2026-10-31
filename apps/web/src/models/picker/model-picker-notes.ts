import { listNote, type ModelList } from "../model-choices.ts";
import type { PickerNote } from "./model-picker-sections.ts";

/* quiet lines under the list; loading shows skeleton rows instead */
export function pickerNotes(list: ModelList, favouritesProblem: string | null): PickerNote[] {
  const notes: PickerNote[] = [];
  const note = list.kind === "loading" ? null : listNote(list);

  if (note !== null) {
    notes.push({ text: note, retry: true });
  }

  if (favouritesProblem !== null) {
    notes.push({ text: favouritesProblem, retry: false });
  }

  return notes;
}
