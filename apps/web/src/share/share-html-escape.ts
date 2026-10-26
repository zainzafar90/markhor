const ENTITIES: Record<string, string> = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  '"': "&quot;",
  "'": "&#39;",
};

const REDACTED = "[redacted]";

export function escapeHtml(text: string): string {
  return text.replace(/[&<>"']/g, (mark) => ENTITIES[mark] ?? mark);
}

/* escaped text; a hidden value is marked so a reader sees where it was */
export function escapeText(text: string): string {
  return text.split(REDACTED).map(escapeHtml).join(`<mark class="hidden">${REDACTED}</mark>`);
}
