import SwiftUI

/* -screen approval-long-end scrolls the summary for captures */
enum ScrollCapture {
    @MainActor
    static func toEnd(_ reader: ScrollViewProxy, id: String) async {
        guard LaunchOptions.current.screen == "approval-long-end" else {
            return
        }

        try? await Task.sleep(nanoseconds: 800_000_000)
        reader.scrollTo(id, anchor: .bottom)
    }
}
