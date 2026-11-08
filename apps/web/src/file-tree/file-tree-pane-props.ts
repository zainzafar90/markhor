import type { ReferenceDir } from "../contract/workspace/project-contract.ts";

export type FileTreePaneProps = {
  conversationId: string;
  references: readonly ReferenceDir[];
  /* null when no project search can open */
  onSearchProject: (() => void) | null;
};
