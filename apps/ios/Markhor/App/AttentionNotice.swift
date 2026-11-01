import Foundation

/* notices never name a chat */
enum AttentionNotice {
    static let title = "Markhor"

    static func body(failed: Bool) -> String {
        failed ? "A chat failed" : "A chat needs you"
    }

    static func link(chatId: String, pairingId: String) -> String {
        "markhor://chat/\(chatId)?p=\(pairingId)"
    }

    static func isAppScheme(_ scheme: String?) -> Bool {
        guard let scheme = scheme?.lowercased() else {
            return false
        }

        return scheme == "markhor"
    }

    /* tagged links open only on a paired server */
    static func chatTarget(
        in url: URL, serverFor: (String) -> String?, fallback: String?
    ) -> (serverId: String, chatId: String)? {
        guard isAppScheme(url.scheme), url.host == "chat",
              let id = url.pathComponents.dropFirst().first
        else {
            return nil
        }

        guard let tagged = pairing(in: url) else {
            return fallback.map { ($0, id) }
        }

        return serverFor(tagged).map { ($0, id) }
    }

    private static func pairing(in url: URL) -> String? {
        URLComponents(url: url, resolvingAgainstBaseURL: false)?
            .queryItems?.first { $0.name == "p" }?.value
    }

    /* a chat on the shelf is still running */
    static func isRunning(_ snapshot: InboxSnapshot) -> Bool {
        (snapshot.cards + snapshot.shelf).contains { $0.status == .working }
    }
}
