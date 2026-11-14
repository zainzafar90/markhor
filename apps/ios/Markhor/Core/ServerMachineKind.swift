/* the server sends no machine kind: a Mac name means a laptop */
enum ServerMachineKind: Equatable {
    case laptop
    case server
    case unknown

    static func of(name: String, host: String = "") -> ServerMachineKind {
        guard !name.isEmpty || !host.isEmpty else {
            return .unknown
        }

        return "\(name) \(host)".lowercased().contains("mac") ? .laptop : .server
    }

    var icon: LucideIcon {
        self == .laptop ? .laptop : .server
    }

    var symbol: String {
        switch self {
        case .laptop: "laptopcomputer"
        case .server: "server.rack"
        case .unknown: "desktopcomputer"
        }
    }
}
