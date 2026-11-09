/* Derived from Zeron (MIT, © 2026 Wing) */
import Foundation

@MainActor
final class QuestionViewModel: ObservableObject {
    enum Phase {
        case loading
        case ready(QuestionDetail)
        case failed(String)
    }

    private static let otherLimit = 1000

    @Published private(set) var phase: Phase = .loading
    @Published private(set) var picked: [String: [String]] = [:]
    @Published var other: [String: String] = [:]
    @Published private(set) var busy = false
    @Published private(set) var notice: String?

    private let model: AppModel
    private let serverId: String
    private let ticket: String?
    private let conversationId: String
    private let questionId: String?

    init(model: AppModel, serverId: String, conversationId: String, questionId: String? = nil) {
        self.model = model
        self.serverId = serverId
        ticket = model.ticket(for: serverId)
        self.conversationId = conversationId
        self.questionId = questionId
    }

    func load() async {
        do {
            phase = .ready(try await model.client(for: serverId, ticket: ticket).questionDetail(conversationId: conversationId, ticket: ticket))
        } catch {
            CoreLog.failed("question-detail", error)
            phase = .failed(userMessage(for: error))
        }
    }

    func toggle(_ label: String, in item: QuestionItem) {
        Haptics.tick()

        var labels = picked[item.id] ?? []

        if let index = labels.firstIndex(of: label) {
            labels.remove(at: index)
        } else if item.multiSelect {
            labels.append(label)
        } else {
            labels = [label]
            other[item.id] = ""
        }

        picked[item.id] = labels
    }

    func typedOther(for item: QuestionItem) {
        if !item.multiSelect, !(other[item.id] ?? "").isEmpty {
            picked[item.id] = []
        }
    }

    func answers(_ detail: QuestionDetail) -> [AnswerInput] {
        detail.items.map { item in
            let typed = Self.clean(other[item.id])

            return AnswerInput(itemId: item.id, labels: picked[item.id] ?? [], other: typed.isEmpty ? nil : typed)
        }
    }

    func complete(_ detail: QuestionDetail) -> Bool {
        answers(detail).allSatisfy { !$0.labels.isEmpty || $0.other != nil }
    }

    func submit(_ detail: QuestionDetail) async -> Bool {
        await finish("answer-question") { [model, serverId, ticket, answers = answers(detail)] in
            try await model.client(for: serverId, ticket: ticket).answerQuestion(questionId: detail.questionId, answers: answers, ticket: ticket)
        }
    }

    func retry() async {
        phase = .loading
        await load()
    }

    /* skip uses the card's id before detail loads */
    func skip() async -> Bool {
        var id = questionId

        if id == nil, case .ready(let detail) = phase {
            id = detail.questionId
        }

        guard let id else {
            notice = "Could not find this question. Try again."
            return false
        }

        return await finish("skip-question") { [model, serverId, ticket] in
            try await model.client(for: serverId, ticket: ticket).skipQuestion(questionId: id, ticket: ticket)
        }
    }

    private func finish(_ name: String, _ work: () async throws -> Void) async -> Bool {
        busy = true
        defer { busy = false }

        notice = await model.perform(name, work)

        return notice == nil || notice == CoreError.NotPending.userMessage
    }

    private static func clean(_ text: String?) -> String {
        String((text ?? "").trimmingCharacters(in: .whitespacesAndNewlines).prefix(otherLimit))
    }
}
