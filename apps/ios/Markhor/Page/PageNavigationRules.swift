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

    static func decide(current: URL, target: URL?, kind: PageNavigationKind, isMainFrame: Bool) -> PageNavigationDecision {
        guard let target, kind != .form else {
            return .cancel
        }

        if sameDocument(current, target) {
            return .allow
        }

        return isMainFrame && kind == .link && isWeb(target) ? .ask : .cancel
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
