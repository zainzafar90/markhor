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

    /* tagged links open only for their pairing */
    static func chatId(in url: URL, current pairingId: String?) -> String? {
        guard isAppScheme(url.scheme), url.host == "chat", let current = pairingId,
              let id = url.pathComponents.dropFirst().first
        else {
            return nil
        }

        let tagged = pairing(in: url)

        return tagged == nil || tagged == current ? id : nil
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
