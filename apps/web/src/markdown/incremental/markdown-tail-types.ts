import type { CodeFence, MdDocument } from "../parse/markdown-tree.ts";

/* state left by frozen text */
export type TailBase = { fence: CodeFence | null; spans: number };

/* leading nodes are final; offset ends them */
export type Freeze = { nodes: number; offset: number; fence: CodeFence | null; spans: number };

export type TailResult = { doc: MdDocument; freeze: Freeze | null };

/* key names the stream; base marks a tail */
export type ParseHint = { key?: string; base?: TailBase };
