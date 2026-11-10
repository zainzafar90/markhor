# Notices

- `src/ui/placement.ts`, `src/ui/segmented.tsx`, `src/ui/tooltip.tsx` and `src/ui/roving-keys.ts` are rewritten
  from deesign (`apps/studio-web/src/ui/`), Copyright (c) 2026 Wing, MIT License.
- `src/markdown/markdown-mend*.ts` and `src/errors/error-secrets*.ts` are TypeScript rewrites of parts of
  deesign (`crates/markdown/src/mend.rs`, `apps/studio-web/src/engine/error-mask*.ts`), MIT License,
  Copyright (c) 2026 Wing.
- The streaming Markdown mend follows the approach of `remend` from streamdown, Apache License 2.0,
  Copyright 2023 Vercel, Inc. No streamdown code is copied.
- The named theme palettes in `src/theme/theme-named.ts` and the VS Code mapping in `src/theme/theme-vscode*.ts`
  are ported from deesign's theme crate (`crates/theme/src/builtins.rs`, `vscode.rs`), Copyright (c) 2026 Wing,
  MIT License. The palettes themselves come from Catppuccin, Tokyo Night, Dracula, GitHub Primer and Ayu (each MIT).
- The Claude, OpenAI (Codex), OpenCode, Pi, Cursor and Antigravity marks in `src/harness/harness-mark-*.ts`, and the matching iOS and Android
  vector assets, are path data from comet `crates/ui/assets/icons/*-mark.svg`, Copyright (c) 2026 Wing, MIT License.
  The marks remain trademarks of their owners.
- The extra palettes in `src/theme/theme-seeds-classic.ts` are ported from comet's theme crate
  (`crates/theme/src/builtins.rs`), Copyright (c) 2026 Wing, MIT License. Each keeps its upstream licence, all MIT:
  VS Code Dark+ and Light+ (microsoft/vscode), Gruvbox (jdinhify/vscode-theme-gruvbox), Rosé Pine (rose-pine/vscode),
  Nord (nordtheme/visual-studio-code), One Dark Pro (Binaryify/OneDark-Pro), Atom One Dark
  (akamud/vscode-theme-onedark), Night Owl (sdras/night-owl-vscode-theme), Winter is Coming
  (johnpapa/vscode-winteriscoming), Palenight (whizkydee/vscode-palenight-theme), SynthWave '84
  (robb0wen/synthwave-vscode), Cobalt2 (wesbos/cobalt2-vscode) and Andromeda (EliverLara/Andromeda).
- The palettes in `src/theme/theme-seeds-popular.ts` come from Solarized (altercation/solarized), Monokai
  (microsoft/vscode `theme-monokai`), Everforest (sainnhe/everforest), Kanagawa (rebelot/kanagawa.nvim), One Light
  (atom/one-light-syntax), Catppuccin (catppuccin/catppuccin), Rosé Pine (rose-pine/rose-pine-theme), Vitesse
  (antfu/vscode-theme-vitesse), Poimandres (drcmda/poimandres-theme) and Tokyo Night
  (tokyo-night/tokyo-night-vscode-theme), each MIT.
- The palettes in `src/theme/theme-seeds-editor.ts` come from Horizon (jolaleye/horizon-theme-vscode), Aura
  (daltonmenezes/aura-theme), Min (miguelsolorio/min-theme), Abyss, Kimbie Dark and Quiet Light (microsoft/vscode), Vesper
  (raunofreiberg/vesper), GitHub Dark Dimmed (primer/github-vscode-theme), Moonlight (atomiks/moonlight-vscode-theme) and Oceanic Next
  (voronianski/oceanic-next-color-scheme), each MIT.
- The palettes in `src/theme/theme-seeds-terminal.ts` come from Tomorrow (chriskempson/tomorrow-theme), Kanagawa
  (rebelot/kanagawa.nvim), Nightfox (EdenEast/nightfox.nvim), Oxocarbon (nyoom-engineering/oxocarbon.nvim), Flexoki
  (kepano/flexoki), Gruvbox Material (sainnhe/gruvbox-material), Jellybeans (nanotech/jellybeans.vim), Iceberg
  (cocopon/iceberg.vim), PaperColor (NLKNguyen/papercolor-theme), Sonokai (sainnhe/sonokai) and Srcery
  (srcery-colors/srcery-vim), each MIT.
- Shades of Purple is left out: comet lists its licence as MIT with an additional upstream condition, which is not
  clearly permissive.
- Outfit (headlines in setup) is by The Outfit Project Authors, SIL Open Font License 1.1, via `@fontsource-variable/outfit`.
- `src/worktrees/cleanup/worktree-held.ts`: a chat held for usage-limit recovery never shows a Stale badge (from T3 Code
  `apps/server/src/storageCleanup.ts`, `heldForLimitRecovery`), Copyright (c) 2026 T3 Tools Inc., MIT License.
- The Codex plan note shown above the to-do list (`src/todo/todo-panel.tsx`) follows T3 Code's plan `explanation`
  (`apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts`), Copyright (c) 2026 T3 Tools Inc., MIT License.
- `src/transcript/command-label/` ports the shell, PowerShell, cd, env and sudo unwrapping and its tests from T3 Code
  (`packages/client-runtime/src/work-log/commandLabel.ts`, `commandLabel.test.ts`), Copyright (c) 2026 T3 Tools Inc., MIT License.
- `src/contract/git/pull-request-write-contract.ts` (`OpenPrChat`): the open-in-worktree request for a pull request (from T3 Code `apps/server/src/git/GitManager.ts` `preparePullRequestThread`), Copyright (c) 2026 T3 Tools Inc., MIT License.
- `src/pull-requests/moved/pr-review-reanchor.ts`: a pending line comment is checked against the new head's diff and
  called outdated when its line, or a range crossing hunks, is not in a hunk (from T3 Code `apps/web/src/reviewCommentContext.ts`
  `resolveDiffReviewPosition` and `components/pullRequest/pullRequestDiff.logic.ts` `isLineInFileDiff`), Copyright (c) 2026
  T3 Tools Inc., MIT License.
- `src/pull-requests/chat/pr-open-chat-button.tsx`: the Open in a worktree chat button for a pull request (from T3 Code
  `apps/server/src/git/GitManager.ts` `preparePullRequestThread`; setup scripts never run), Copyright (c) 2026 T3 Tools Inc., MIT License.
- `usageLimitResetAt` in `src/schedule/schedule-resume-model.ts` ports the usage-limit reset rule of `packages/shared/src/orchestrationV2ThreadError.ts` from T3 Code, Copyright (c) 2026 T3 Tools Inc., MIT License.
- `shrinkUnder` in `src/attachments/attachment-limits.ts` ports the quality and size step ladder of `apps/web/src/lib/imageCompression.ts` from T3 Code, Copyright (c) 2026 T3 Tools Inc., MIT License. The `heic-to` decoder is not ported.
- `src/transcript/stream/transcript-delta-coalescer.ts` ports the per-block text delta merge of `apps/server/src/orchestration-v2/Adapters/ProviderTextDeltaCoalescer.ts` from T3 Code, Copyright (c) 2026 T3 Tools Inc., MIT License. Ours flushes per animation frame on the web side only.
- `src/retry-edit/files/resend-file-copy.ts` follows the keep-existing-files rule of T3 Code `apps/web/src/components/chat/queuedMessageEdit.ts`, Copyright (c) 2026 T3 Tools Inc., MIT License. Adding new files while editing is not ported.
- `src/reply-comments/terminal-comment.ts` and `src/terminal/chat/terminal-add-to-chat.ts` port the terminal selection context (label, line range, empty check) of `apps/web/src/lib/terminalContext.ts` from T3 Code, Copyright (c) 2026 T3 Tools Inc., MIT License. Ours rides the existing reply-comment tray and goes out as message text.
- `src/projects/browse-paging.ts` (`readTypedPath`): the typed folder path with `~`, absolute and relative forms and a last-part filter (from T3 Code `apps/server/src/workspace/WorkspaceEntries.ts`, `browse`), Copyright (c) 2026 T3 Tools Inc., MIT License.
- `src/shortcuts/shortcut-actions.ts` (`SlotId`, `defaultBindings`): up to two key combos per action, from T3 Code `packages/shared/src/keybindings.ts`, Copyright (c) 2026 T3 Tools Inc., MIT License. Ours is a fixed two slots per action, not T3's ordered rule list with `when` clauses.
- `src/contract/workspace/project-contract.ts`, `src/projects/project-chat-defaults.tsx`: the project default agent and account fields and their set or clear shape (from T3 Code `packages/contracts/src/project.ts`, `defaultModelSelection`), Copyright (c) 2026 T3 Tools Inc., MIT License.
- `src/git/diff-view/diff-test-file.ts` ports the test and generated file path rules of `packages/shared/src/changedFileKind.ts` from T3 Code, Copyright (c) 2026 T3 Tools Inc., MIT License.
- The markdown-aware paste, the document text worker and the snooze presets follow T3 Code `apps/web/src/markdown-clipboard.ts`, `apps/server/src/provider/documentTextWorker.ts` and `packages/client-runtime/src/state/threadSettled.ts`, Copyright (c) 2026 T3 Tools Inc., MIT License.
- `src/theme/openvsx/`: searching OpenVSX and installing a VS Code theme (from T3 Code `apps/web/src/openVsxThemes.ts`), Copyright (c) 2026 T3 Tools Inc., MIT License.
- `src/auth/proof/`: building the signed request proof in the browser (from T3 Code `packages/client-runtime/src/relay/dpopProof.ts`), Copyright (c) 2026 T3 Tools Inc., MIT License.
