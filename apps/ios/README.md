# Markhor iOS

iOS 17+ UIKit app on the Rust core (`crates/mobile-core`). The simulator build signs locally with the project team; a build with `CODE_SIGNING_ALLOWED=NO` runs but cannot save a pairing (keychain needs the signature).

```sh
xcodebuild -project apps/ios/Markhor.xcodeproj -scheme Markhor -sdk iphonesimulator \
  -destination 'generic/platform=iOS Simulator' -derivedDataPath apps/ios/build \
  build
xcrun simctl boot "iPhone 17 Pro"
xcrun simctl install booted apps/ios/build/Build/Products/Debug-iphonesimulator/Markhor.app
xcrun simctl launch booted local.markhor.mobile
```

The "Rust core" build phase runs `scripts/ios/build-core.sh` and writes bindings to the git-ignored `Markhor/Generated/`.
`MARKHOR_SKIP_CORE=1` reuses the last core build. Colours in `Markhor/Design/R4Tokens.swift` are generated:
`node --experimental-strip-types scripts/mobile/gen-tokens.ts`.

Unit tests do not need the keychain, so they keep `CODE_SIGNING_ALLOWED=NO`; use the signed build above for pairing by hand.
