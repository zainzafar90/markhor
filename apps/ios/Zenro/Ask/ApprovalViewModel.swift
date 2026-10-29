import Foundation

@MainActor
final class ApprovalViewModel: ObservableObject {
    enum Phase {
        case loading
        case ready(ApprovalDetail)
        case failed(String)
    }

    @Published private(set) var phase: Phase = .loading
    @Published var reachedEnd = false
    @Published private(set) var busy = false
    @Published private(set) var notice: String?

    let model: AppModel
    private let conversationId: String

    init(model: AppModel, conversationId: String, preset: ApprovalDetail? = nil) {
        self.model = model
        self.conversationId = conversationId

        if let preset {
            phase = .ready(preset)
        }
    }

    func load() async {
        if case .ready = phase {
            return
        }

        await fetch()
    }

    func retry() async {
        phase = .loading
        await fetch()
    }

    /* deny needs the approval id, so it fetches the detail if missing */
    func deny() async -> Bool {
        busy = true

        if case .ready = phase {} else {
            await fetch()
        }

        busy = false

        guard case .ready(let detail) = phase else {
            notice = "Could not reach the server to deny. Try again."
            return false
        }

        return await decide(detail, allow: false)
    }

    private func fetch() async {
        do {
            phase = .ready(try await model.client.approvalDetail(conversationId: conversationId))
        } catch {
            CoreLog.failed("approval-detail", error)
            phase = .failed(userMessage(for: error))
        }
    }

    /* allow needs full summary seen (X4) */
    func allowEnabled(_ detail: ApprovalDetail, connection: ConnectionState) -> Bool {
        detail.canAllow && reachedEnd && connection == .connected && !busy
    }

    func decide(_ detail: ApprovalDetail, allow: Bool) async -> Bool {
        busy = true
        defer { busy = false }

        let message = await model.perform("decide-approval") { [client = model.client] in
            try await client.decideApproval(approvalId: detail.approvalId, allow: allow)
        }

        guard let message else {
            allow ? Haptics.allow() : Haptics.deny()
            return true
        }

        notice = message
        return message == CoreError.NotPending.userMessage
    }
}
