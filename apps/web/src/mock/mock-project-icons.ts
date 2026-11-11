import type { LoadedImage } from "../files/file-image-loaded.ts";
import type { MockJournal } from "./mock-journal.ts";

const SVG_TYPE = "image/svg+xml";

const HORN =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="7" fill="#0f766e"/><path d="M9 24c0-8 4-12 7-12s7 4 7 12" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round"/></svg>';
const SPARK =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="7" fill="#f59e0b"/><path d="M16 6l3 7 7 3-7 3-3 7-3-7-7-3 7-3z" fill="#fff"/></svg>';

/* only these two named projects carry a favicon */
const ICONS: Record<string, string> = { markhor: HORN, notes: SPARK };

function loaded(svg: string): LoadedImage {
  return {
    kind: "svg",
    type: SVG_TYPE,
    size: svg.length,
    url: `data:${SVG_TYPE};base64,${btoa(svg)}`,
  };
}

export function mockProjectIcon(journal: MockJournal, projectId: string): LoadedImage | null {
  const name = journal.workspace.projects.get(projectId)?.name ?? "";
  const svg = ICONS[name];

  return svg === undefined ? null : loaded(svg);
}
