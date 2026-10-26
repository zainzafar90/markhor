import type { ApiResult } from "../api/zenro-api.ts";
import type { FilesApi } from "../files/files-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { heroPng } from "./mock-demo-images.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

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
];

const SCRATCH_FILES = ["notes.md", "src/app.ts", "src/queue.ts", "src/transcript.ts"];

const SAMPLES: Record<string, string> = {
  ts: "export function formatPrice(cents: number): string {\n  return `$${(cents / 100).toFixed(2)}`;\n}\n",
  tsx: 'import type { ReactElement } from "react";\n\nexport function Hero(): ReactElement {\n  return <h1 className="hero-title">Ship faster</h1>;\n}\n',
  rs: 'fn main() {\n    println!("hello, zenro");\n}\n',
  css: ".hero-title {\n  font-size: 2rem;\n  letter-spacing: -0.02em;\n}\n",
  md: "# zenro-site\n\nRun `pnpm dev` to start.\n",
  json: '{\n  "name": "zenro-site",\n  "private": true\n}\n',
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

export function mockFilesApi(journal: MockJournal, read: Run): FilesApi {
  const env = journal.environmentId;

  return {
    listFiles: (chatId) =>
      read(() => {
        const chat = journal.conversations.get(chatId);

        if (!chat) {
          return rejection(journal, "not_found", "conversation not found");
        }

        const files = chat.projectId ? FILES : SCRATCH_FILES;

        return ok(200, {
          environment_id: env,
          root: chat.cwd,
          root_id: null,
          source: "git",
          files,
          truncated: false,
        });
      }),
    readFile: (chatId, path) =>
      read(() => {
        const chat = journal.conversations.get(chatId);
        const listed = chat?.projectId ? FILES : SCRATCH_FILES;

        if (!chat || !listed.includes(path)) {
          return rejection(journal, "path_not_found", "no file at that path");
        }

        const text = sample(path);

        return ok(200, {
          environment_id: env,
          root_id: null,
          path,
          size: text.length,
          text,
          truncated: false,
          exact: null,
          edit: { kind: "read_only", reason: "edits_disabled" },
        });
      }),
    readImage: (chatId, path) =>
      read(() => {
        const chat = journal.conversations.get(chatId);
        const listed = chat?.projectId ? FILES : SCRATCH_FILES;

        if (!chat || !listed.includes(path) || !path.endsWith(".png")) {
          return rejection(journal, "path_not_found", "no image at that path");
        }

        return ok(200, heroPng());
      }),
  };
}
