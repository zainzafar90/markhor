# Markhor Android

Compose app (minSdk 26, targetSdk 36) on the Rust core (`crates/mobile-core`).

Needs JDK 17+, the Android SDK with NDK 27.2.12479018, `cargo install cargo-ndk --locked`, and
`rustup target add aarch64-linux-android x86_64-linux-android`.

```sh
cd apps/android
echo "sdk.dir=$HOME/Library/Android/sdk" > local.properties
./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n local.markhor.mobile/local.markhor.mobile.app.MainActivity
```

The `buildCoreDebug` and `buildCoreRelease` tasks run `scripts/android/build-core.sh`; each variant builds the core into `app/build/rustJniLibs/<debug|release>/` (release uses the `mobile-dist` profile).
`-PmarkhorSkipCore` reuses the last core build. `MARKHOR_ANDROID_ABIS=x86_64` builds one ABI.
Colours in `design/R4Tokens.kt` are generated: `node --experimental-strip-types scripts/mobile/gen-tokens.ts`.
