# Markhor iOS

iOS 17+ UIKit app on the Rust core (`crates/mobile-core`). Simulator builds only; no signing.

```sh
xcodebuild -project apps/ios/Markhor.xcodeproj -scheme Markhor -sdk iphonesimulator \
  -destination 'generic/platform=iOS Simulator' -derivedDataPath apps/ios/build \
  CODE_SIGNING_ALLOWED=NO build
xcrun simctl boot "iPhone 17 Pro"
xcrun simctl install booted apps/ios/build/Build/Products/Debug-iphonesimulator/Markhor.app
xcrun simctl launch booted local.markhor.mobile
```

The "Rust core" build phase runs `scripts/ios/build-core.sh` and writes bindings to the git-ignored `Markhor/Generated/`.
`MARKHOR_SKIP_CORE=1` reuses the last core build. Colours in `Markhor/Design/R4Tokens.swift` are generated:
`node --experimental-strip-types scripts/mobile/gen-tokens.ts`.
