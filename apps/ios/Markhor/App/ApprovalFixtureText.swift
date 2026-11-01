enum ApprovalFixtureText {
    static let fits = "(head -40 README.md 2>/dev/null; echo ---; wc -l engine/companion/assigned-palette.rules.ts engine/companion/hero-layout.rules.ts engine/rendering/hero-split.adapter.ts apps/studio-web/e2e/brief-live.mjs; echo ---; head -25 engine/companion/assigned-palette.rules.ts; echo ---; head -25 engine/companion/hero-layout.rules.ts; echo ---; head -25 engine/rendering/hero-split.adapter.ts; echo ---; ls -R .claude | head -20; echo ---; ls apps/studio-web/e2e | head -5)"

    static let long = (1...28)
        .map { "pnpm --filter @markhor/web test -- --run tests/theme/step-\($0).test.ts && echo step-\($0) ok" }
        .joined(separator: "\n")
}
