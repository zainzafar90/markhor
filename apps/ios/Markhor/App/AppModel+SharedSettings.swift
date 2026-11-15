import Foundation

extension IdleMode: CaseIterable {
    public static var allCases: [IdleMode] { [.onReturn, .never] }

    var title: String {
        switch self {
        case .onReturn: "When you return"
        case .never: "Never"
        }
    }
}

/* settings the first server keeps for every paired device */
extension AppModel {
    private var settingsServer: String? {
        servers.first?.id
    }

    private func settingsClient() throws -> (MarkhorClient, String?)? {
        guard let id = settingsServer else {
            return nil
        }

        return (try client(for: id), ticket(for: id))
    }

    func settleSharedSettings() async {
        await settleShelf()
        await migrateKeptChats()
    }

    /* the server's value wins; a lone local choice goes up once */
    private func settleShelf() async {
        guard let (client, ticket) = try? settingsClient() else {
            return
        }

        do {
            let server = try await client.shelfSetting(ticket: ticket)

            switch shelfMigration(server: server, local: ShelfPrefs.rule) {
            case .nothing:
                break
            case .adoptServer:
                ShelfPrefs.apply(server.rule)
            case .pushLocal:
                _ = try await client.setShelfSetting(rule: ShelfPrefs.rule, ticket: ticket)
            }
        } catch {
            CoreLog.failed("shelf-settle", error)
        }
    }

    /* shown at once; a refusal puts the old rule back */
    func saveShelf(after: ShelveAfter, keepOpenPrs: Bool) async -> String? {
        let next = ShelfRule(afterDays: after.days, keepOpenPrs: keepOpenPrs)
        let before = ShelfPrefs.rule

        ShelfPrefs.apply(next)

        guard let (client, ticket) = try? settingsClient() else {
            return nil
        }

        do {
            ShelfPrefs.apply(try await client.setShelfSetting(rule: next, ticket: ticket).rule)

            return nil
        } catch {
            CoreLog.failed("shelf-save", error)

            if ShelfPrefs.rule == next {
                ShelfPrefs.apply(before)
            }

            return userMessage(for: error)
        }
    }

    func idleMode(of serverId: String) async -> IdleMode? {
        if let known = idleModes[serverId] {
            return known
        }

        do {
            let mode = try await client(for: serverId).idleMode(ticket: ticket(for: serverId))

            idleModes[serverId] = mode

            return mode
        } catch {
            CoreLog.failed("idle-mode", error)

            return nil
        }
    }

    func saveIdleMode(_ mode: IdleMode) async -> String? {
        guard let id = settingsServer else {
            return nil
        }

        do {
            idleModes[id] = try await client(for: id).setIdleMode(mode: mode, ticket: ticket(for: id))

            return nil
        } catch {
            CoreLog.failed("idle-mode-save", error)

            return userMessage(for: error)
        }
    }

    func setKeepOnDeck(_ card: InboxCard, _ keep: Bool) async -> String? {
        await perform("keep-on-deck") { [self] in
            try await client(for: card.serverId).setKeepOnDeck(conversationId: card.id, keep: keep, ticket: ticket(for: card.serverId))
        }
    }

    /* marks made before the server kept them go up once, then are forgotten */
    private func migrateKeptChats() async {
        let local = ShelfPrefs.legacyKept

        guard !local.isEmpty else {
            return
        }

        _ = await refresh()

        for server in servers {
            guard let client = try? client(for: server.id) else {
                continue
            }

            do {
                let known = try await client.migrateKeptChats(conversationIds: local, ticket: ticket(for: server.id))

                ShelfPrefs.forget(legacyKept: known)
            } catch {
                CoreLog.failed("kept-migrate", error)
            }
        }
    }
}
