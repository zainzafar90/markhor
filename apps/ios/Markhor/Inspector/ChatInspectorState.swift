import Foundation

@MainActor
final class ChatInspectorState: ObservableObject {
    @Published private(set) var title = ""
    @Published private(set) var rows: [InspectorRow] = []
    private weak var shown: ChatViewModel?
    private var observer: NSObjectProtocol?

    init() {
        observer = NotificationCenter.default.addObserver(forName: ChatViewModel.detailsDidChange, object: nil, queue: .main) { [weak self] note in
            MainActor.assumeIsolated {
                if let self, note.object as AnyObject? === self.shown {
                    self.refresh()
                }
            }
        }
    }

    deinit {
        observer.map(NotificationCenter.default.removeObserver)
    }

    func show(_ chat: ChatViewModel?) {
        shown = chat
        refresh()
    }

    private func refresh() {
        title = shown?.header.title ?? ""
        rows = shown.map { ChatInspectorRows.make(header: $0.header, settings: $0.settings) } ?? []
    }
}
