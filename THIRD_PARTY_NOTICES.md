# Third-party notices

## Zeron (MIT)

Source: https://github.com/zeronsh/comet. Markhor's mobile apps borrow structure and code from these files, rewritten for Markhor.

| Markhor file | Zeron source |
|---|---|
| `crates/mobile-core/src/lib.rs` | `crates/mobile/src/lib.rs` |
| `crates/mobile-core/src/bin/uniffi-bindgen.rs` | `crates/mobile/src/bin/uniffi-bindgen.rs` |
| `crates/mobile-core/src/ffi/ffi-client.rs` | `crates/mobile/src/client_ffi/mod.rs` |
| `crates/mobile-core/src/ffi/ffi-client-actions.rs` | `crates/mobile/src/client_ffi/mod.rs` |
| `crates/mobile-core/src/ffi/ffi-listener.rs` | `crates/mobile/src/client_ffi/mod.rs` |
| `crates/mobile-core/src/ffi/ffi-traits.rs` | `crates/mobile/src/client_ffi/mod.rs` |
| `crates/mobile-core/src/rich/rich-model.rs` | `crates/markdown/src/parser.rs` |
| `scripts/ios/build-core.sh` | `scripts/ios/build-core.sh` |
| `scripts/android/build-core.sh` | `scripts/android/build-core.sh` |
| `apps/android/app/build.gradle.kts` | `apps/android/app/build.gradle.kts` |
| `apps/android/gradle/libs.versions.toml` | `apps/android/gradle/libs.versions.toml` |
| `apps/ios/Markhor/App/SceneDelegate.swift` | `apps/ios/Zeron/App/SceneDelegate.swift` |
| `apps/ios/Markhor/App/AppModel.swift` | `apps/ios/Zeron/App/AppModel.swift` |
| `apps/ios/Markhor/App/CoreListener.swift` | `apps/ios/Zeron/App/AppModel.swift` |
| `apps/ios/Markhor/App/RootViewController.swift` | `apps/ios/Zeron/App/SceneDelegate.swift` |
| `apps/ios/Markhor/Deck/DeckViewController.swift` | `apps/ios/Zeron/Threads/SessionListController.swift` |
| `apps/ios/Markhor/Deck/DeckCardCell.swift` | `apps/ios/Zeron/Threads/SessionCell.swift` |
| `apps/ios/Markhor/Ask/QuestionSheet.swift` | `apps/ios/Zeron/Composer/QuestionPanel.swift` |
| `apps/ios/Markhor/Ask/QuestionViewModel.swift` | `apps/ios/Zeron/Composer/QuestionPanel.swift` |
| `apps/ios/Markhor/Ask/QuestionItemView.swift` | `apps/ios/Zeron/Composer/QuestionPanel.swift` |
| `apps/ios/Markhor/Design/ToastView.swift` | `apps/ios/Zeron/Design/Toast.swift` |
| `apps/android/app/src/main/java/local/markhor/mobile/app/MainActivity.kt` | `apps/android/app/src/main/java/sh/zeron/android/MainActivity.kt` |
| `apps/android/app/src/main/java/local/markhor/mobile/app/MarkhorApplication.kt` | `apps/android/app/src/main/java/sh/zeron/android/ZeronApplication.kt` |
| `apps/android/app/src/main/java/local/markhor/mobile/app/MarkhorModel.kt` | `apps/android/app/src/main/java/sh/zeron/android/core/AppModel.kt` |
| `apps/android/app/src/main/java/local/markhor/mobile/deck/DeckScreen.kt` | `apps/android/app/src/main/java/sh/zeron/android/ui/SessionsScreen.kt` |
| `apps/android/app/src/main/java/local/markhor/mobile/deck/DeckList.kt` | `apps/android/app/src/main/java/sh/zeron/android/ui/SessionsScreen.kt` |
| `apps/android/app/src/main/java/local/markhor/mobile/deck/DeckCard.kt` | `apps/android/app/src/main/java/sh/zeron/android/ui/SessionsScreen.kt` |
| `apps/android/app/src/main/java/local/markhor/mobile/ask/AskQuestionSheet.kt` | `apps/android/app/src/main/java/sh/zeron/android/ui/QuestionPanel.kt` |

```
MIT License

Copyright (c) 2026 Wing

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Gradle wrapper files in `apps/android` are Apache-2.0 (Gradle Inc.).
