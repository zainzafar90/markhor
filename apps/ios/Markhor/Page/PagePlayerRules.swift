import Foundation

enum PageState: Equatable {
    case loading
    case playing
    case stopped(String)
    case unavailable
    case unsupported
}

/* what the transcript shows, as counts that only grow */
struct PageReloadSignal: Equatable {
    var shows: Int
    var runEnds: Int
}

enum PagePlayerRules {
    static let renewLead: TimeInterval = 120
    static let label = "Agent-built page"
    static let stoppedText = "The page stopped. Reload"
    static let unavailableText = "not available"
    static let unsupportedText = "Playing pages needs iOS 18.4"

    /* below 18.4 the file picker cannot be refused */
    static func canPlay(on version: OperatingSystemVersion) -> Bool {
        version.majorVersion > 18 || (version.majorVersion == 18 && version.minorVersion >= 4)
    }

    static var canPlayHere: Bool {
        canPlay(on: ProcessInfo.processInfo.operatingSystemVersion)
    }

    /* about two minutes before the link ends */
    static func renewDelay(expiresIn secs: UInt64) -> TimeInterval {
        max(TimeInterval(secs) - renewLead, 1)
    }

    static func cardTitle(fileName: String, openedTitle: String?) -> String {
        guard let openedTitle, !openedTitle.trimmingCharacters(in: .whitespaces).isEmpty else {
            return fileName
        }

        return openedTitle
    }

    static func outcome(for error: Error) -> PageState {
        guard let error = error as? CoreError else {
            return .stopped("The page could not open. Reload")
        }

        switch error {
        case .Rejected(let status, _, _, _) where status == 429:
            return .stopped("Too many tries. Reload in a moment")
        case .Rejected:
            return .unavailable
        case .Offline:
            return .stopped("No answer from the server. Reload")
        default:
            return .stopped("The page could not open. Reload")
        }
    }

    static func reloads(from before: PageReloadSignal, to after: PageReloadSignal) -> Bool {
        after.shows > before.shows || after.runEnds > before.runEnds
    }

    static func signal(rows: [ChatRow], path: String) -> PageReloadSignal {
        var next = PageReloadSignal(shows: 0, runEnds: 0)

        for row in rows {
            switch row.body {
            case .fileCard(let files, _) where files.contains { $0.path == path }: next.shows += 1
            case .runEnd: next.runEnds += 1
            default: break
            }
        }

        return next
    }
}
