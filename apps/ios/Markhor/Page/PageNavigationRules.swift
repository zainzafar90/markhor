import WebKit

enum PageNavigationKind: Equatable {
    case link
    case form
    case reload
    case other
}

enum PageNavigationDecision: Equatable {
    case allow
    case ask
    case cancel
}

/* page may only reload itself, or ask */
enum PageNavigationRules {
    static func kind(of type: WKNavigationType) -> PageNavigationKind {
        switch type {
        case .linkActivated: .link
        case .formSubmitted, .formResubmitted: .form
        case .reload: .reload
        default: .other
        }
    }

    /* main frame: the link; its one child: the content */
    static func decide(current: URL, target: URL?, kind: PageNavigationKind, isMainFrame: Bool) -> PageNavigationDecision {
        guard let target, kind != .form else {
            return .cancel
        }

        if isOwnDocument(current: current, target: target, isMainFrame: isMainFrame) {
            return .allow
        }

        return kind == .link && isWeb(target) ? .ask : .cancel
    }

    static func isOwnDocument(current: URL, target: URL, isMainFrame: Bool) -> Bool {
        if isMainFrame {
            return sameDocument(current, target)
        }

        return contentURL(of: current).map { isTicketed(target, content: $0) } ?? false
    }

    /* the wrapper adds a one-use ?t=<hex> ticket */
    static func isTicketed(_ target: URL, content: URL) -> Bool {
        guard var parts = URLComponents(url: target, resolvingAgainstBaseURL: false),
              let query = parts.percentEncodedQuery, query.hasPrefix("t=") else {
            return false
        }

        let ticket = query.dropFirst(2)

        guard !ticket.isEmpty, ticket.allSatisfy({ $0.isHexDigit && !$0.isUppercase }) else {
            return false
        }

        parts.percentEncodedQuery = nil

        return parts.url.map { sameDocument(content, $0) } ?? false
    }

    /* the wrapper at /page/<id> frames /page/<id>/content */
    static func contentURL(of link: URL) -> URL? {
        guard var parts = URLComponents(url: link, resolvingAgainstBaseURL: false),
              isWeb(link) else {
            return nil
        }

        let segments = parts.path.split(separator: "/", omittingEmptySubsequences: false)

        guard segments.count == 3, segments[0].isEmpty, segments[1] == "page", !segments[2].isEmpty else {
            return nil
        }

        parts.path += "/content"
        parts.fragment = nil

        return parts.url
    }

    static func isWeb(_ url: URL) -> Bool {
        let scheme = url.scheme?.lowercased()

        return (scheme == "http" || scheme == "https") && !(url.host ?? "").isEmpty
    }

    /* same address; only the #fragment may differ */
    static func sameDocument(_ current: URL, _ target: URL) -> Bool {
        withoutFragment(current) == withoutFragment(target)
    }

    private static func withoutFragment(_ url: URL) -> String {
        guard var parts = URLComponents(url: url, resolvingAgainstBaseURL: false) else {
            return url.absoluteString
        }

        parts.fragment = nil

        return parts.string ?? url.absoluteString
    }
}
