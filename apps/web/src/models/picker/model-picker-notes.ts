import { listNote, type ModelList } from "../model-choices.ts";
import type { PickerNote } from "./model-picker-sections.ts";

/* quiet lines under list; loading shows skeletons */
export function pickerNotes(
  list: ModelList,
  favouritesProblem: string | null,
  blocked: string | null = null,
): PickerNote[] {
  const notes: PickerNote[] = blocked === null ? [] : [{ text: blocked, retry: false }];
  const note = list.kind === "loading" ? null : listNote(list);

  if (note !== null) {
    notes.push({ text: note, retry: true });
  }

  if (favouritesProblem !== null) {
    notes.push({ text: favouritesProblem, retry: false });
  }

  return notes;
}
