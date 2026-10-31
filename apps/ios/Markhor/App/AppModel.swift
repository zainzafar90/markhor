/* Derived from Zeron (MIT, © 2026 Wing) */
import Combine
import Foundation

@MainActor
final class AppModel: ObservableObject {
    let client: MarkhorClient
    let options: LaunchOptions

    @Published private(set) var snapshot: InboxSnapshot
    @Published private(set) var usage: UsageIsland?
    @Published private(set) var connection: ConnectionState
    @Published var unpairedNotice = false
    @Published private(set) var pairLink: String?

    private var announced = Set<String>()
    private var seededAsks = false
    private var unpairedByUser = false
    private var hadPairing = false
    private var pairingId: String?
    private var network: NetworkWatch?
    var onPairingChange: (() -> Void)?

    init(options: LaunchOptions) throws {
        let listener = CoreListener()
        let client = try ClientFactory.make(options, listener: listener)

        self.client = client
        self.options = options
        snapshot = client.inboxSnapshot()
        usage = client.usageIsland()
        connection = client.connectionState()
        pairingId = client.pairingId()
        listener.attach(self)
        announceNewAsks()
    }

    var host: String? {
        client.pairedHost()
    }

    func pull(_ scope: ChangeScope) {
        switch scope {
        case .inbox:
            snapshot = client.inboxSnapshot()
            announceNewAsks()
        case .connection:
            setConnection(client.connectionState())
            notePairing()
        case .usage:
            usage = client.usageIsland()
        }
    }

    func resume() {
        client.resume()
        network = network ?? NetworkWatch { [weak self] in self?.client.networkChanged() }

        if options.demo {
            Task { _ = await refresh() }
        }
    }

    func suspend() {
        network = nil
        client.suspend()
    }

    func noteInput() {
        client.noteInput()
    }

    func dismissAway() {
        client.dismissAway()
        pull(.inbox)
    }

    func receivePairLink(_ link: String) {
        pairLink = link
    }

    func consumePairLink() {
        pairLink = nil
    }

    func perform(_ name: String, _ work: () async throws -> Void) async -> String? {
        do {
            try await BackgroundWork.run(name, work)
            return nil
        } catch {
            CoreLog.failed(name, error)
            noteUnpaired(error)
            return userMessage(for: error)
        }
    }

    func refresh() async -> String? {
        await perform("refresh") { [client] in try await client.refresh() }
    }

    func unpair() -> String? {
        unpairedByUser = true

        do {
            try client.unpair()
            pull(.connection)
            pull(.inbox)
            return nil
        } catch {
            unpairedByUser = false
            CoreLog.failed("unpair", error)
            return userMessage(for: error)
        }
    }

    /* a new or ended pairing leaves nothing of the old one on screen */
    private func notePairing() {
        let current = client.pairingId()

        guard current != pairingId else {
            return
        }

        pairingId = current
        AttentionNotices.clearAll()
        onPairingChange?()
    }

    private func noteUnpaired(_ error: Error) {
        guard case .Unpaired? = error as? CoreError else {
            return
        }

        setConnection(.unpaired)
    }

    private func setConnection(_ next: ConnectionState) {
        let previous = connection

        if UnpairNotice.shows(next: next, hadPairing: hadPairing || previous.isPaired, leftByChoice: unpairedByUser) {
            unpairedNotice = true
        }

        if next == .unpaired {
            hadPairing = false
        } else {
            unpairedNotice = false
            unpairedByUser = false
            hadPairing = hadPairing || previous.isPaired || client.pairedHost() != nil
        }

        connection = next
    }

    private func announceNewAsks() {
        let keys = snapshot.cards.compactMap { card -> String? in
            card.ask == nil ? nil : "\(card.id)-\(card.waitingSinceMs ?? 0)"
        }

        defer { announced.formUnion(keys) }

        guard seededAsks else {
            seededAsks = true
            return
        }

        if keys.contains(where: { !announced.contains($0) }) {
            Haptics.needsYou()
        }
    }
}
