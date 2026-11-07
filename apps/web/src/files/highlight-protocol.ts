import type { CodeLine } from "../markdown/parse/markdown-tree.ts";

export type HighlightRequest = { id: number; text: string; language: string | null };

export type HighlightResponse = { id: number; lines: CodeLine[] };
