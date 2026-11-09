type CodeRoot = { querySelectorAll(selector: string): Iterable<{ click(): void }> };

/* code expander, windowed-blocks sentinel */
const MORE = ".md-code-more, .md-window-more";

export function revealCodeFences(row: CodeRoot): boolean {
  let expanded = false;

  for (const button of row.querySelectorAll(MORE)) {
    button.click();
    expanded = true;
  }

  return expanded;
}
