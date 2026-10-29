/* an under-cap command that needs scrolling, for captures */
enum ApprovalFixtureText {
    static let long = (1...28)
        .map { "pnpm --filter @zenro/web test -- --run tests/theme/step-\($0).test.ts && echo step-\($0) ok" }
        .joined(separator: "\n")
}
