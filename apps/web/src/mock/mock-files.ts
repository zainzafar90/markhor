import type { ApiResult } from "../api/zenro-api.ts";
import type { FilesApi } from "../files/files-api.ts";
import type { MockJournal } from "./mock-journal.ts";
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
];

const SAMPLES: Record<string, string> = {
  ts: "export function formatPrice(cents: number): string {\n  return `$${(cents / 100).toFixed(2)}`;\n}\n",
  tsx: 'import type { ReactElement } from "react";\n\nexport function Hero(): ReactElement {\n  return <h1 className="hero-title">Ship faster</h1>;\n}\n',
  rs: 'fn main() {\n    println!("hello, zenro");\n}\n',
  css: ".hero-title {\n  font-size: 2rem;\n  letter-spacing: -0.02em;\n}\n",
  md: "# zenro-site\n\nRun `pnpm dev` to start.\n",
  json: '{\n  "name": "zenro-site",\n  "private": true\n}\n',
};

function sample(path: string): string {
  const extension = path.split(".").pop() ?? "";

  return SAMPLES[extension] ?? `# ${path}\n`;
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

        const files = chat.projectId ? FILES : ["notes.md"];

        return ok(200, {
          environment_id: env,
          root: chat.cwd,
          source: "git",
          files,
          truncated: false,
        });
      }),
    readFile: (chatId, path) =>
      read(() => {
        const chat = journal.conversations.get(chatId);
        const listed = chat?.projectId ? FILES : ["notes.md"];

        if (!chat || !listed.includes(path)) {
          return rejection(journal, "path_not_found", "no file at that path");
        }

        const text = sample(path);

        return ok(200, { environment_id: env, path, size: text.length, text, truncated: false });
      }),
  };
}
