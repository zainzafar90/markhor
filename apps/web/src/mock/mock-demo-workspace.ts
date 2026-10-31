import type { DiffFile } from "../contract/git/git-contract.ts";
import type { MockApi } from "./mock-api.ts";
import { seedConversation, type SeedTurn } from "./mock-seed.ts";
import {
  backdateChat,
  daysAgoIso,
  seedDiff,
  seedDirs,
  seedProject,
  seedTurnDiffs,
  textFile,
  worktreeOf,
} from "./workspace/mock-workspace-seed.ts";

export type VpsProjects = { markhor: string; site: string; notes: string };

const HERO_TURNS: SeedTurn[] = [
  {
    prompt: "Build the landing page hero from the card patterns reference.",
    tool: true,
    reply:
      "Added `src/components/hero.tsx` using the card grid from the reference folder, wired it " +
      "into `src/pages/index.tsx`, and dropped the old banner. The testimonials JSON grew a lot; " +
      "it's in the diff but too large to show inline.",
  },
  {
    prompt: "Add the hero image and the testimonials, then commit and pull main.",
    tool: true,
    reply: "Added `public/hero.png` and `data/testimonials.json`, committed, and pulled main.",
  },
  {
    prompt: "Tighten the hero heading copy.",
    reply: "Shortened the heading and kept the card grid as it was.",
  },
];

export function seedVpsProjects(api: MockApi, extra: number): VpsProjects {
  seedDirs(
    api,
    ["samples/card-patterns", "Documents", "Downloads", "projects/scratchpad"],
    ["samples/dashboard-kit", "projects/old-experiments"],
  );
  seedDirs(
    api,
    Array.from(
      { length: 260 },
      (_, index) => `code-archive/repo-${String(index).padStart(3, "0")}`,
    ),
    ["code-archive/repo-007", "code-archive/repo-042"],
  );

  for (let index = 0; index < extra; index += 1) {
    seedProject(api, {
      folder: `projects/sample-${String(index).padStart(4, "0")}`,
      isGitRepo: index % 3 !== 0,
      remote: false,
      daysAgo: 20 + index / 10,
    });
  }

  const markhor = seedProject(api, {
    folder: "projects/markhor",
    isGitRepo: true,
    remote: true,
    daysAgo: 1,
  });
  const site = seedProject(api, {
    folder: "projects/markhor-site",
    isGitRepo: true,
    remote: false,
    harness: "claude",
    daysAgo: 0,
  });
  const notes = seedProject(api, {
    folder: "projects/notes",
    isGitRepo: false,
    remote: false,
    daysAgo: 9,
  });
  const project = api.server.journal.workspace.projects.get(site);

  if (project) {
    project.references = [
      {
        path: "/home/zain/samples/card-patterns",
        hint: "card patterns are in src/components/cards",
      },
    ];
  }

  return { markhor, site, notes };
}

const HEAD_MOVE = {
  from: "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
  to: "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391",
};

function heroDiff(api: MockApi, conversationId: string): void {
  const hero = textFile("src/components/hero.tsx", {
    remove: [],
    add: [
      "export function Hero(): ReactElement {",
      "  return (",
      '    <Section className="hero">',
      "      <h1>Work on four projects at once.</h1>",
      "      <CardGrid cards={HERO_CARDS} />",
      "    </Section>",
      "  );",
      "}",
    ],
  });
  const page = textFile("src/pages/index.tsx", {
    remove: ["import { Banner } from '../components/banner';", "  <Banner />"],
    add: ["import { Hero } from '../components/hero';", "  <Hero />"],
  });
  const image: DiffFile = {
    path: "public/hero.png",
    old_path: null,
    status: "added",
    additions: null,
    deletions: null,
    patch: { kind: "binary" },
  };
  const data: DiffFile = {
    path: "src/data/testimonials.json",
    old_path: "data/testimonials.json",
    status: "renamed",
    additions: 9000,
    deletions: 0,
    patch: { kind: "too_large", bytes: 412_000 },
  };
  const heading = textFile("src/components/hero.tsx", {
    remove: ["      <h1>Work on four projects at once.</h1>"],
    add: ["      <h1>Four projects. One window.</h1>"],
  });

  seedDiff(api, conversationId, [hero, page, image, data]);
  seedTurnDiffs(api, conversationId, [
    { files: [hero, page] },
    { files: [image, data], headMoved: HEAD_MOVE },
    { files: [heading] },
  ]);
}

export function seedVpsWorkspaceChats(api: MockApi, projects: VpsProjects): void {
  const markhorTree = { projectId: projects.markhor, mode: "worktree" as const };
  const backups = seedConversation(api, "Encrypted backups to R2", [], null, markhorTree);
  const spike = seedConversation(api, "Spike: SSE over HTTP/3", [], null, markhorTree);
  const merged = seedConversation(api, "Rename queue events", [], null, markhorTree);
  const hero = seedConversation(api, "Landing page hero", HERO_TURNS, null, {
    projectId: projects.site,
    mode: "worktree",
  });

  backdateChat(api, backups, 1.2);
  backdateChat(api, merged, 2);
  Object.assign(worktreeOf(api, backups), {
    pr_url: "https://github.com/zain/markhor/pull/12",
    pr_number: 12,
  });
  Object.assign(worktreeOf(api, merged), { state: "merged", merged: true });
  Object.assign(worktreeOf(api, spike), { state: "abandoned", uncommitted: 3 });
  Object.assign(worktreeOf(api, hero), { uncommitted: 4, created_at: daysAgoIso(0) });
  backdateChat(api, spike, 4).archivedAt = daysAgoIso(4);
  heroDiff(api, hero);
  api.server.journal.workspace.untracked.push({
    project_id: projects.site,
    path: "/home/zain/projects/markhor-site/.markhor-worktrees/old-experiment",
    branch: null,
  });
}

export function seedMacDemo(api: MockApi): void {
  seedDirs(api, ["Pictures/2026", "Desktop"], ["code/dotfiles"]);

  const photos = seedProject(api, {
    folder: "code/photo-sorter",
    isGitRepo: true,
    remote: true,
    daysAgo: 0.5,
  });

  seedProject(api, { folder: "code/dotfiles", isGitRepo: true, remote: true, daysAgo: 30 });

  const chat = seedConversation(api, "Sort by EXIF date", [], null, {
    projectId: photos,
    mode: "worktree",
  });

  backdateChat(api, chat, 0.4);
  Object.assign(worktreeOf(api, chat), { uncommitted: 1 });
  seedDiff(api, chat, [
    textFile("src/sort.ts", {
      remove: ["  return files;"],
      add: ["  return files.toSorted(byExifDate);"],
    }),
  ]);
}
