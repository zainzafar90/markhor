import type { ApiResult } from "../api/api-result.ts";
import type { LoadedImage } from "../files/file-image-loaded.ts";
import type { FilesApi } from "../files/files-api.ts";
import type { MediaApi } from "../media/media-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import type { FileEdit } from "../contract/workspace/folder-files-contract.ts";
import { demoImages, heroPng } from "./mock-demo-images.ts";
import { fileStore, mockExact, storeKey } from "./mock-file-store.ts";
import { mockProjectIcon } from "./mock-project-icons.ts";
import { REFERENCE_FILES } from "./mock-reference-files.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

const FILES = [
  ".github/workflows/ci.yml",
  ".gitignore",
  "README.md",
  "package.json",
  "pnpm-lock.yaml",
  "tsconfig.json",
  "vite.config.ts",
  "public/favicon.svg",
  "src/main.tsx",
  "src/app/app-root.tsx",
  "src/app/app-routes.ts",
  "src/components/cards/card-grid.tsx",
  "src/components/cards/pricing-card.tsx",
  "src/components/hero/hero.tsx",
  "src/components/hero/hero.css",
  "src/components/nav/site-nav.tsx",
  "src/lib/format-price.ts",
  "src/lib/format-price.test.ts",
  "src/styles/tokens.css",
  "docs/deploy.md",
  "docs/release notes/october plan.md",
  "scripts/release.sh",
  "server/src/main.rs",
  "server/Cargo.toml",
  "src/app.ts",
  "src/queue.ts",
  "src/transcript.ts",
  "src/components/hero.tsx",
  "src/pages/index.tsx",
  "src/data/testimonials.json",
  "public/hero.png",
  "docs/img/flow.png",
  "docs/img/spinner.svg",
];

const SCRATCH_FILES = ["notes.md", "src/app.ts", "src/queue.ts", "src/transcript.ts"];

const SAMPLES: Record<string, string> = {
  ts: "export function formatPrice(cents: number): string {\n  return `$${(cents / 100).toFixed(2)}`;\n}\n",
  tsx: 'import type { ReactElement } from "react";\n\nexport function Hero(): ReactElement {\n  return <h1 className="hero-title">Ship faster</h1>;\n}\n',
  rs: 'fn main() {\n    println!("hello, markhor");\n}\n',
  css: ".hero-title {\n  font-size: 2rem;\n  letter-spacing: -0.02em;\n}\n",
  md: "# markhor-site\n\nRun `pnpm dev` to start.\n\n![hero](public/hero.png)\n\n## Deploy\n\n![flow](docs/img/flow.png)\n\n- one\n- two\n",
  json: '{\n  "name": "markhor-site",\n  "private": true\n}\n',
};

export function mockFolderFiles(hasProject: boolean): readonly string[] {
  return hasProject ? FILES : SCRATCH_FILES;
}

/* long enough that a link can land mid-file */
export function sample(path: string): string {
  const extension = path.split(".").pop() ?? "";
  const body = SAMPLES[extension] ?? `# ${path}\n`;
  const filler = Array.from({ length: 40 }, (_, n) => `// step ${n + 1}\n`).join("");

  return extension === "ts" || extension === "tsx" ? `${filler}${body}` : body;
}

const SPINNER_SVG =
  '<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96"><script>document.title="ran"</script><circle cx="48" cy="48" r="36" fill="none" stroke="#6cb0ff" stroke-width="8"/></svg>';

function imageFor(path: string): LoadedImage | null {
  const drawn = demoImages.get(path);

  if (drawn !== undefined) {
    return { kind: "raster", type: drawn.type, size: drawn.size, blob: drawn };
  }

  if (path.endsWith(".png")) {
    const blob = heroPng();

    return {
      kind: "raster",
      type: blob.type,
      size: blob.size,
      blob,
      box: { width: 240, height: 120 },
    };
  }

  if (path.endsWith(".svg")) {
    const type = "image/svg+xml";

    return {
      kind: "svg",
      type,
      size: SPINNER_SVG.length,
      url: `data:${type};base64,${btoa(SPINNER_SVG)}`,
    };
  }

  return null;
}

type MockRoot = { root: string; files: readonly string[] };

function rootOf(journal: MockJournal, chatId: string, rootId: string | null): MockRoot | null {
  const chat = journal.conversations.get(chatId);

  if (!chat) {
    return null;
  }

  if (rootId === null) {
    const named = fileStore(journal).listings.get(chatId);

    const base = named ?? mockFolderFiles(chat.projectId !== null);
    const changed = (journal.workspace.diffs.get(chatId) ?? [])
      .filter((file) => file.status !== "deleted")
      .map((file) => file.path);

    return { root: chat.cwd, files: [...new Set([...base, ...changed])] };
  }

  const project = chat.projectId ? journal.workspace.projects.get(chat.projectId) : undefined;

  return project?.references.some((reference) => reference.path === rootId)
    ? { root: rootId, files: REFERENCE_FILES }
    : null;
}

function editState(rootId: string | null, enabled: boolean): FileEdit {
  if (rootId !== null) {
    return { kind: "read_only", reason: "reference_root" };
  }

  return enabled ? { kind: "editable" } : { kind: "read_only", reason: "edits_disabled" };
}

export function mockFilesApi(journal: MockJournal, read: Run): FilesApi & MediaApi {
  const env = journal.environmentId;
  const missing = (what: string): ApiResult<never> =>
    rejection(journal, "path_not_found", `no ${what} at that path`);

  return {
    listFiles: (chatId, options) =>
      read(() => {
        const found = rootOf(journal, chatId, options?.rootId ?? null);

        if (!found) {
          return rejection(journal, "not_found", "conversation or folder not found");
        }

        return ok(200, {
          environment_id: env,
          root: found.root,
          root_id: options?.rootId ?? null,
          source: "git",
          files: [...found.files],
          links: [],
          changed: [],
          truncated: false,
        });
      }),
    readFile: (chatId, path, rootId) =>
      read(() => {
        const found = rootOf(journal, chatId, rootId ?? null);

        if (!found || !found.files.includes(path)) {
          return missing("file");
        }

        const store = fileStore(journal);
        const text = rootId
          ? sample(path)
          : (store.texts.get(storeKey(chatId, path)) ?? sample(path));

        return ok(200, {
          environment_id: env,
          root_id: rootId ?? null,
          path,
          size: text.length,
          text,
          truncated: false,
          exact: mockExact(text),
          edit: editState(rootId ?? null, store.editsEnabled),
        });
      }),
    readImage: (chatId, path, rootId) =>
      read(() => {
        const found = rootOf(journal, chatId, rootId ?? null);
        const image = imageFor(path);

        return found?.files.includes(path) && image ? ok(200, image) : missing("image");
      }),
    readProjectIcon: (projectId) =>
      read(() => {
        const icon = mockProjectIcon(journal, projectId);

        return icon ? ok(200, icon) : missing("icon");
      }),
    readMedia: (chatId, path, rootId) =>
      read(() => {
        const found = rootOf(journal, chatId, rootId ?? null);

        return found?.files.includes(path) ? ok(200, new Blob([])) : missing("media");
      }),
    linkMedia: () => read(() => missing("media link")),
  };
}
