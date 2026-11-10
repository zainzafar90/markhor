import Foundation

/* what a markhor://new link asks for */
struct NewChatPrefill: Equatable {
    static let maxPromptLength = 4_000

    let prompt: String
    let project: String?

    init?(url: URL) {
        guard url.host == "new",
              let items = URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems
        else {
            return nil
        }

        func value(_ name: String) -> String? {
            items.first { $0.name == name }?.value
        }

        let prompt = Self.clean(value("prompt") ?? "")
        let project = value("project")?.trimmingCharacters(in: .whitespacesAndNewlines)

        self.prompt = prompt
        self.project = project?.isEmpty == false ? String(project!.prefix(200)) : nil
    }

    /* drop control characters, keep newlines and tabs, cap length */
    static func clean(_ raw: String) -> String {
        let kept = raw.unicodeScalars.filter { scalar in
            scalar == "\n" || scalar == "\t" || !CharacterSet.controlCharacters.contains(scalar)
        }

        return String(String.UnicodeScalarView(kept)).prefix(maxPromptLength).description
    }

    /* the project's id when a server lists it by id or name */
    func match(in groups: [ServerProjects]) -> (server: String, project: String)? {
        guard let wanted = project?.lowercased() else {
            return nil
        }

        for group in groups where group.online {
            if let found = group.projects.first(where: { $0.id.lowercased() == wanted })
                ?? group.projects.first(where: { $0.name.lowercased() == wanted }) {
                return (group.serverId, found.id)
            }
        }

        return nil
    }
}
