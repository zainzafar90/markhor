type CodeRoot = { querySelectorAll(selector: string): Iterable<{ click(): void }> };

export function revealCodeFences(row: CodeRoot): boolean {
  let expanded = false;

  for (const button of row.querySelectorAll(".md-code-more")) {
    button.click();
    expanded = true;
  }

  return expanded;
}
