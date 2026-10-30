# Android shell

Tauri 2 shell, bundle id `local.markhor.mobile`, min SDK 24. It opens the same pair page and paired-server page as iOS. `gen/android` is generated and git-ignored; `cargo tauri android init` recreates it.

## Toolchain (one time)

- JDK: Android Studio's JBR. `ANDROID_HOME=~/Library/Android/sdk`.
- `cmdline-tools` and an NDK (`ndk;27.2.12479018`) through `sdkmanager`. `NDK_HOME=$ANDROID_HOME/ndk/27.2.12479018`.
- `rustup target add aarch64-linux-android x86_64-linux-android`.

- TLS: vendored OpenSSL, system CA store. rustls was tried: its platform verifier needs a Maven AAR from GitHub plus JNI init, so it stayed out.
- Vendored OpenSSL builds need `aarch64-linux-android-ranlib` and `-ar` on PATH; symlink the NDK's `llvm-ranlib` and `llvm-ar` to those names in a scratch dir.
- The emulator image here is arm64 (`aarch64`); the bundled page is served from `http://tauri.localhost`.

## Build and run

```sh
cd apps/desktop/src-tauri
cargo tauri android init --ci
cargo tauri android build --debug --apk -t aarch64   # x86_64 for an Intel emulator
adb install -r gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
adb shell am start -n local.markhor.mobile/.MainActivity
```

Debug builds allow `http` to loopback only. For a local server: `adb reverse tcp:<port> tcp:<port>`, then pair with `markhor://pair?...` using `127.0.0.1:<port>`. Release builds need `https`.

## What is native

- `plugins/markhor-android`: Kotlin plugin, Rust-callable only (no page command). Pairing is AES-GCM sealed with an Android Keystore key; preferences hold ciphertext only. Haptics use the system vibrator.
- Deep link `markhor://` comes from the deep-link plugin's manifest intent filter. External links go to the system browser through the opener plugin.
- Backup: vault prefs are excluded from cloud backup and device transfer. Release refuses cleartext; debug allows `127.0.0.1` and `localhost` only (network security config in the plugin's debug and release source sets).
- Only permanent failures (bad tag, invalidated key, malformed record) wipe the vault; anything else says try again and keeps it. Wipe and token saves share one lock. Classifier test: `./gradlew :tauri-plugin-markhor-android:testDebugUnitTest` in `gen/android`. After a wipe pairing continues; storage is checked before a one-use code is claimed.
- System bars: the plugin pads the WebView for status bar, cutout and keyboard.
- Page IPC is the same origin-pinned runtime capability as iOS.
