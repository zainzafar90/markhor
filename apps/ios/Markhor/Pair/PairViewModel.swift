import UIKit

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
    private let onClaimed: () -> Void
    private var link = ""

    init(model: AppModel, initialLink: String?, onClaimed: @escaping () -> Void) {
        self.model = model
        self.onClaimed = onClaimed

        if let initialLink {
            text = initialLink
            review()
        }
    }

    /* clipboard read only on tap (X3) */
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
            phase = .confirm(try model.fleet.pairPreview(link: candidate))
            link = candidate
            error = nil
        } catch {
            CoreLog.failed("pair-preview", error)
            self.error = Self.reason(error)
        }

        text = ""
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

        model.claimingPair = true

        var replaced: String?
        let message = await model.perform("pair-claim") { [fleet = model.fleet] in
            replaced = try await fleet.pairClaim(link: claimed).replaced
        }

        link = ""

        guard let message else {
            onClaimed()
            model.unpairedNotice = false
            model.pull(.connection)
            model.pull(.inbox)

            if let replaced {
                model.show(notice: "\(replaced) now uses \(preview.host).")
            }

            try? await Task.sleep(for: .seconds(0.5))
            model.finishClaim()
            return
        }

        phase = .entry
        error = message
        model.claimingPair = false
    }

    /* refused-link reason from core shows as is */
    private static func reason(_ error: Error) -> String {
        guard case .Invalid(let reason)? = error as? CoreError else {
            return userMessage(for: error)
        }

        return reason
    }
}
