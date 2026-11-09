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
    @Published var overflows = false
    @Published private(set) var busy = false
    @Published private(set) var notice: String?

    let model: AppModel
    private let serverId: String
    private let ticket: String?
    private let conversationId: String
    private let approvalId: String?

    init(
        model: AppModel, serverId: String, conversationId: String, approvalId: String? = nil,
        preset: ApprovalDetail? = nil
    ) {
        self.model = model
        self.serverId = serverId
        ticket = model.ticket(for: serverId)
        self.conversationId = conversationId
        self.approvalId = approvalId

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

    /* deny uses the card's id; fetch is fallback */
    func deny() async -> Bool {
        if case .ready(let detail) = phase {
            return await decide(detail, allow: false)
        }

        if let approvalId {
            return await send(allow: false, approvalId: approvalId)
        }

        busy = true
        await fetch()
        busy = false

        guard case .ready(let detail) = phase else {
            notice = "Could not reach the server to deny. Try again."
            return false
        }

        return await decide(detail, allow: false)
    }

    private func fetch() async {
        do {
            phase = .ready(try await model.client(for: serverId, ticket: ticket).approvalDetail(conversationId: conversationId, ticket: ticket))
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
        await send(allow: allow, approvalId: detail.approvalId)
    }

    private func send(allow: Bool, approvalId: String) async -> Bool {
        busy = true
        defer { busy = false }

        let message = await model.perform("decide-approval") { [model, serverId, ticket] in
            try await model.client(for: serverId, ticket: ticket).decideApproval(approvalId: approvalId, allow: allow, ticket: ticket)
        }

        guard let message else {
            allow ? Haptics.allow() : Haptics.deny()
            return true
        }

        notice = message
        return message == CoreError.NotPending.userMessage
    }
}
