import { reorderKeys, type DropPlace } from "./sidebar-sort.ts";

export type UserSection = { id: string; name: string; projects: readonly string[] };

export const MAX_SECTIONS = 20;
export const MAX_NAME = 40;
const DEFAULT_NAME = "New section";

function isSection(value: unknown): value is UserSection {
  if (typeof value !== "object" || value === null) {
    return false;
  }

  const { id, name, projects } = value as Record<string, unknown>;

  return (
    typeof id === "string" &&
    id !== "" &&
    typeof name === "string" &&
    Array.isArray(projects) &&
    projects.every((key) => typeof key === "string")
  );
}

function uniqueIds(sections: readonly UserSection[]): UserSection[] {
  const ids = new Set<string>();

  return sections.filter((section) => !ids.has(section.id) && ids.add(section.id) !== null);
}

/* a project lives in one section */
function dedupe(sections: readonly UserSection[]): UserSection[] {
  const seen = new Set<string>();

  return sections.map((section) => ({
    ...section,
    projects: section.projects.filter((key) => !seen.has(key) && seen.add(key) !== null),
  }));
}

export function parseSections(raw: string | null): readonly UserSection[] {
  try {
    const parsed: unknown = JSON.parse(raw ?? "[]");

    if (Array.isArray(parsed)) {
      return dedupe(uniqueIds(parsed.filter(isSection)).slice(0, MAX_SECTIONS));
    }
  } catch {
    /* unreadable sections read as none */
  }

  return [];
}

export function cleanName(raw: string): string {
  return raw
    .replace(/\p{Cc}/gu, " ")
    .replace(/\s+/g, " ")
    .trim()
    .slice(0, MAX_NAME);
}

function nameTaken(sections: readonly UserSection[], name: string, except: string): boolean {
  const lower = name.toLowerCase();

  return sections.some((s) => s.id !== except && s.name.toLowerCase() === lower);
}

/* null when fine, else the problem to show */
export function nameProblem(
  sections: readonly UserSection[],
  raw: string,
  except: string,
): string | null {
  const name = cleanName(raw);

  if (name === "") {
    return "Give the section a name.";
  }

  return nameTaken(sections, name, except) ? "A section already has that name." : null;
}

function freshName(sections: readonly UserSection[]): string {
  for (let n = 1; ; n += 1) {
    const name = n === 1 ? DEFAULT_NAME : `${DEFAULT_NAME} ${n}`;

    if (!nameTaken(sections, name, "")) {
      return name;
    }
  }
}

/* unchanged list when full */
export function addSection(sections: readonly UserSection[], id: string): UserSection[] {
  return sections.length >= MAX_SECTIONS
    ? [...sections]
    : [...sections, { id, name: freshName(sections), projects: [] }];
}

export function renameSection(
  sections: readonly UserSection[],
  id: string,
  raw: string,
): UserSection[] {
  const name = cleanName(raw);

  return nameProblem(sections, raw, id) === null
    ? sections.map((s) => (s.id === id ? { ...s, name } : s))
    : [...sections];
}

export function removeSection(sections: readonly UserSection[], id: string): UserSection[] {
  return sections.filter((s) => s.id !== id);
}

/* null section id takes the project out */
export function assignProject(
  sections: readonly UserSection[],
  key: string,
  sectionId: string | null,
): UserSection[] {
  return sections.map((s) => {
    const rest = s.projects.filter((each) => each !== key);

    return s.id === sectionId ? { ...s, projects: [...rest, key] } : { ...s, projects: rest };
  });
}

export function moveSection(
  sections: readonly UserSection[],
  id: string,
  target: string,
  place: DropPlace,
): UserSection[] {
  const ids = reorderKeys(
    sections.map((s) => s.id),
    id,
    target,
    place,
  );

  return ids.flatMap((each) => sections.filter((s) => s.id === each));
}

export function sectionOf(sections: readonly UserSection[], key: string): string | null {
  return sections.find((s) => s.projects.includes(key))?.id ?? null;
}

export type Bucket<T> = { section: UserSection | null; projects: T[] };

/* sections in order, then unsectioned projects */
export function bucketProjects<T extends { key: string }>(
  projects: readonly T[],
  sections: readonly UserSection[],
): Bucket<T>[] {
  const inSection = new Set(sections.flatMap((s) => s.projects));
  const named = sections.map((section) => ({
    section,
    projects: projects.filter((p) => section.projects.includes(p.key)),
  }));

  return [...named, { section: null, projects: projects.filter((p) => !inSection.has(p.key)) }];
}
