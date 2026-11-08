export function imagesNoteText(accepts: boolean | null): string {
  if (accepts === true) {
    return "This model reads images.";
  }

  if (accepts === false) {
    return "This model cannot read images; send them as saved paths.";
  }

  return "Image support for this model is not known; images go as images.";
}
