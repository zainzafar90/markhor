export const PROJECT_COLORS: readonly string[] = [
  "#45c2a8",
  "#f09a5b",
  "#a48af5",
  "#7aa7f7",
  "#e98bb5",
  "#e8b04e",
];

/* stable per project id, so a colour never moves */
export function projectColor(projectId: string | null): string {
  const id = projectId ?? "";
  let hash = 0;

  for (const char of id) {
    hash = (hash * 31 + (char.codePointAt(0) ?? 0)) % 1_000_003;
  }

  return PROJECT_COLORS[hash % PROJECT_COLORS.length] ?? PROJECT_COLORS[0] ?? "#a48af5";
}

/* two letters: first of two words, else the first two */
export function monogram(name: string | null): string {
  const words = (name ?? "").split(/[^\p{L}\p{N}]+/u).filter((word) => word !== "");
  const [first, second] = words;

  if (first === undefined) {
    return "··";
  }

  const letters = second === undefined ? first.slice(0, 2) : `${first[0]}${second[0]}`;

  return letters.toUpperCase();
}
