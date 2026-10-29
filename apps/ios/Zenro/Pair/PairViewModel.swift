import UIKit

/* S1/X3: preview first, claim only after a tap */
@MainActor
final class PairViewModel: ObservableObject {
    enum Phase {
        case entry
        case confirm(PairPreview)
        case claiming(PairPreview)
    }

    @Published var text = ""
    @Published private(set) var phase: Phase = .entry
    @Published private(set) var error: String?

    private let model: AppModel
    private var link = ""

    init(model: AppModel, initialLink: String?) {
        self.model = model

        if let initialLink {
            text = initialLink
            review()
        }
    }

    /* the clipboard is read only here, on a tap */
    func paste() {
        text = UIPasteboard.general.string ?? ""
        review()
    }

    func scanned(_ value: String) {
        text = value
        review()
    }

    func review() {
        let candidate = text.trimmingCharacters(in: .whitespacesAndNewlines)

        guard !candidate.isEmpty else {
            error = "Paste the pairing link first."
            return
        }

        do {
            phase = .confirm(try model.client.pairPreview(link: candidate))
            link = candidate
            error = nil
        } catch {
            CoreLog.failed("pair-preview", error)
            self.error = userMessage(for: error)
        }
    }

    func cancel() {
        phase = .entry
        link = ""
        error = nil
    }

    func claim() async {
        guard case .confirm(let preview) = phase else {
            return
        }

        phase = .claiming(preview)

        let claimed = link
        let message = await model.perform("pair-claim") { [client = model.client] in
            try await client.pairClaim(link: claimed)
        }

        link = ""
        model.consumePairLink()

        guard let message else {
            model.unpairedNotice = false
            model.pull(.connection)
            model.pull(.inbox)
            return
        }

        phase = .entry
        error = message
    }
}
