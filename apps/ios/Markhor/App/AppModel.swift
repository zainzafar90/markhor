/* Derived from Zeron (MIT, © 2026 Wing) */
import Combine
import Foundation

@MainActor
final class AppModel: ObservableObject {
    nonisolated let fleet: MarkhorFleet
    let options: LaunchOptions

    @Published private(set) var snapshot: InboxSnapshot
    @Published private(set) var usage: UsageIsland?
    @Published private(set) var connection: ConnectionState
    @Published private(set) var servers: [ServerSummary]
    @Published var unpairedNotice = false
    var claimingPair = false
    @Published var notice: String?
    @Published var pairLink: String?

    var idleModes: [String: IdleMode] = [:]
    private var announced = Set<String>()
    private var seededAsks = false
    private var unpairedByUser = false
    private var hadPairing = false
    private var pairingIds: Set<String>
    private var tickets: [String: String]
    private var network: NetworkWatch?
    var onPairingChange: (() -> Void)?
    var onServerLost: ((String) -> Void)?
    var onCloneProgress: (owner: UUID, run: () -> Void)?

    init(options: LaunchOptions) throws {
        let listener = CoreListener()
        let fleet = try ClientFactory.make(options, listener: listener)

        fleet.pruneEmptySlots()
        fleet.setShelfRule(rule: ShelfPrefs.rule)
        ShelfPrefs.onChange = { rule in fleet.setShelfRule(rule: rule) }
        self.fleet = fleet
        self.options = options
        snapshot = fleet.inboxSnapshot()
        usage = fleet.usageIsland()
        connection = fleet.connectionState()
        servers = fleet.servers()
        pairingIds = Self.pairingIds(of: fleet)
        AttentionNotices.reconcile(keeping: pairingIds)
        tickets = Self.tickets(of: fleet)
        listener.attach(self)
        announceNewAsks()
    }

    func pull(_ scope: ChangeScope) {
        switch scope {
        case .inbox:
            snapshot = fleet.inboxSnapshot()
            announceNewAsks()
        case .connection:
            noteServers(fleet.servers())
            setConnection(fleet.connectionState())
            notePairing()

            if servers.count > 1 {
                snapshot = fleet.inboxSnapshot()
            }
        case .usage:
            usage = fleet.usageIsland()
        case .clone:
            onCloneProgress?.run()
        }
    }

    func resume() {
        fleet.resume()
        network = network ?? NetworkWatch { [weak self] in self?.fleet.networkChanged() }

        if options.demo {
            Task { _ = await refresh() }
        }
    }

    func suspend() {
        network = nil
        fleet.suspend()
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

    func refreshServers() {
        pull(.connection)
    }

    func remove(serverId: String) -> String? {
        unpairedByUser = true

        do {
            try fleet.remove(serverId: serverId)
            pull(.connection)
            pull(.inbox)
            return nil
        } catch {
            unpairedByUser = false
            CoreLog.failed("unpair", error)
            return userMessage(for: error)
        }
    }

    private func noteServers(_ next: [ServerSummary]) {
        let gone = servers.filter { old in !next.contains { $0.id == old.id } }
        let changed = next.map(\.id) != servers.map(\.id)

        servers = next

        if changed {
            usage = fleet.usageIsland()
        }

        gone.forEach { onServerLost?($0.id) }
        gone.forEach { ChatImageDisk.shared.removeEnvironment($0.id) }

        if !unpairedByUser, !next.isEmpty, let name = gone.first?.name {
            show(notice: "\(name) unpaired this phone.")
        }
    }

    /* new or ended pairing clears old state */
    private func notePairing() {
        let current = Self.pairingIds(of: fleet)
        let lost = pairingIds.subtracting(current)
        let nextTickets = Self.tickets(of: fleet)

        /* a replaced pairing voids its open chats */
        for (server, ticket) in nextTickets where tickets[server].map({ $0 != ticket }) == true {
            onServerLost?(server)
        }

        pairingIds = current
        tickets = nextTickets

        guard !lost.isEmpty else {
            return
        }

        if current.isEmpty {
            AttentionNotices.clearAll()
        } else {
            AttentionNotices.clear(pairingIds: lost)
        }

        onPairingChange?()
    }

    private func noteUnpaired(_ error: Error) {
        guard case .Unpaired? = error as? CoreError else {
            return
        }

        pull(.connection)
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
            hadPairing = hadPairing || previous.isPaired || !servers.isEmpty
        }

        connection = next

        if next == .connected, previous != .connected {
            Task { await settleSharedSettings() }
        }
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
