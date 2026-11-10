import Foundation

enum PullRequestText {
    static func state(_ state: PullRequestState) -> String {
        switch state {
        case .open: "Open"
        case .draft: "Draft"
        case .merged: "Merged"
        case .closed: "Closed"
        }
    }

    static func checks(_ checks: PullRequestChecks?) -> String? {
        switch checks {
        case .passing: "Checks passing"
        case .failing: "Checks failing"
        case .pending: "Checks running"
        case nil: nil
        }
    }

    /* "#12 by sam" */
    static func byline(_ row: PullRequestRow) -> String {
        row.author.isEmpty ? "#\(row.number)" : "#\(row.number) by \(row.author)"
    }

    /* only web links open in the system browser */
    static func link(_ address: String) -> URL? {
        guard let url = URL(string: address), ["https", "http"].contains(url.scheme?.lowercased()) else {
            return nil
        }

        return url
    }
}
