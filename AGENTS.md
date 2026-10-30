# Markhor repository entry point

Read these before working:
1. [ENGINEERING.md](ENGINEERING.md): code rules. They override everything else.
2. [README.md](README.md): what exists and how to run and check it.
3. The contract in `docs/superpowers/specs/` (wave 1, runtime and v2). Only the integrator changes
   `crates/contract`; a piece that needs a change asks.

`agent-workspace-plan/` is background only. Don't follow its process or status files.

## Safety

- Native Claude Code, Codex and OpenCode only. Preserve their native login, billing, permissions and sessions.
- Commit locally on `main` (the old plan lives on `legacy-plan`). Don't push, deploy, buy anything, read or copy credentials, run live agent
  prompts, or change auth or security settings without Zain's explicit OK.
- Never claim a check passed without running it. Say what wasn't verified.
- Anything deferred goes in the morning summary or a debt note right away.
