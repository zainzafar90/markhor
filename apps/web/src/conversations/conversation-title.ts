export const MAX_TITLE_CHARS = 120;

/* mirrors the server's rename rule */
export function titleProblem(title: string): string | null {
  const trimmed = title.trim();

  if (trimmed === "") {
    return "Title can't be empty.";
  }

  if ([...trimmed].length > MAX_TITLE_CHARS) {
    return `Title must be ${MAX_TITLE_CHARS} characters or fewer.`;
  }

  if (/\p{Cc}/u.test(trimmed)) {
    return "Title can't contain control characters.";
  }

  return null;
}
