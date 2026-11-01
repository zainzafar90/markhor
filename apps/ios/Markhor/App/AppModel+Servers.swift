extension AppModel {
    var firstServerId: String {
        servers.first?.id ?? "primary"
    }

    nonisolated func client(for serverId: String) throws -> MarkhorClient {
        guard let client = fleet.client(serverId: serverId) else {
            throw CoreError.Invalid(reason: "That server is no longer paired.")
        }

        return client
    }

    nonisolated func ticket(for serverId: String) -> String? {
        fleet.pairingTicket(serverId: serverId)
    }

    /* a sheet stays with the pairing that opened it */
    nonisolated func client(for serverId: String, ticket: String?) throws -> MarkhorClient {
        guard let ticket, let client = fleet.clientForTicket(serverId: serverId, ticket: ticket) else {
            throw CoreError.Invalid(reason: "That server is no longer paired.")
        }

        return client
    }

    nonisolated static func tickets(of fleet: MarkhorFleet) -> [String: String] {
        let pairs = fleet.servers().compactMap { server in
            fleet.pairingTicket(serverId: server.id).map { (server.id, $0) }
        }

        return Dictionary(pairs, uniquingKeysWith: { _, last in last })
    }

    nonisolated static func pairingIds(of fleet: MarkhorFleet) -> Set<String> {
        Set(fleet.servers().compactMap { fleet.client(serverId: $0.id)?.pairingId() })
    }

    func receivePairLink(_ link: String) {
        pairLink = link
    }

    func consumePairLink() {
        pairLink = nil
    }

    /* a link that arrived meanwhile opens after */
    func finishClaim() {
        claimingPair = false

        if let waiting = pairLink {
            pairLink = waiting
        }
    }

    func noteInput() {
        fleet.noteInput()
    }

    func dismissAway() {
        fleet.dismissAway()
        pull(.inbox)
    }

    func refresh() async -> String? {
        await perform("refresh") { [fleet] in try await fleet.refresh() }
    }

    func show(notice text: String) {
        notice = text
        Task { [weak self] in
            try? await Task.sleep(for: .seconds(8))

            if self?.notice == text {
                self?.notice = nil
            }
        }
    }
}
