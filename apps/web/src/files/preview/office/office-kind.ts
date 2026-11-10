export type OfficeKind = "docx" | "xlsx" | "pptx";

const KINDS: readonly OfficeKind[] = ["docx", "xlsx", "pptx"];

export function officeKind(path: string): OfficeKind | null {
  const extension = path.split("/").pop()?.split(".").pop()?.toLowerCase();

  return KINDS.find((kind) => kind === extension) ?? null;
}
