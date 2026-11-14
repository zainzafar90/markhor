/* null: nothing changes, so no mark */
export function imageSendNote(accepts: boolean | null, asFiles: boolean): string | null {
  if (asFiles) {
    return "Sent as a saved path, not as an image.";
  }

  if (accepts === false) {
    return "This model cannot read images. Turn on Send as saved paths in the more menu.";
  }

  return null;
}
