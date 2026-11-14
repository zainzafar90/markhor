import Foundation

/* hides finished tool groups; failures always show */
enum ChatToolDisplay: String, CaseIterable {
    case showAll, hideSuccessful, hideAll

    static let didChange = Notification.Name("markhor.chatToolDisplay.didChange")
    private static let key = "markhor.chatToolDisplay"
    private static var cached = load()

    static var current: ChatToolDisplay {
        get { cached }
        set {
            cached = newValue
            UserDefaults.standard.set(newValue.rawValue, forKey: key)
            NotificationCenter.default.post(name: didChange, object: nil)
        }
    }

    var title: String {
        switch self {
        case .showAll: "Show all"
        case .hideSuccessful: "Hide successful"
        case .hideAll: "Hide all"
        }
    }

    func hides(_ tools: [ToolLine]) -> Bool {
        switch self {
        case .showAll: false
        case .hideSuccessful: !tools.isEmpty && tools.allSatisfy { $0.status == .done }
        case .hideAll: !tools.contains { $0.status == .failed }
        }
    }

    func visible(_ keys: [String], row: (String) -> ChatRow?) -> [String] {
        guard self != .showAll else {
            return keys
        }

        return keys.filter { key in
            guard case .toolGroup(_, let tools, _, _)? = row(key)?.body else {
                return true
            }

            return !hides(tools)
        }
    }

    private static func load() -> ChatToolDisplay {
        ChatToolDisplay(rawValue: UserDefaults.standard.string(forKey: key) ?? "") ?? .showAll
    }
}
