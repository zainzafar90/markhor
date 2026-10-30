import SwiftUI
import UIKit

extension AgentKind {
    var markAsset: String {
        switch self {
        case .claude: "mark-claude"
        case .codex: "mark-codex"
        case .opencode: "mark-opencode"
        case .pi: "mark-pi"
        case .cursor: "mark-cursor"
        case .acp: "mark-acp"
        case .fake: "mark-fake"
        }
    }

    var displayName: String {
        switch self {
        case .claude: "Claude"
        case .codex: "Codex"
        case .opencode: "OpenCode"
        case .pi: "Pi"
        case .cursor: "Cursor"
        case .acp: "ACP agent"
        case .fake: "Fake agent"
        }
    }

    var keepsOwnColor: Bool {
        self == .claude
    }
}

final class AgentMarkView: UIImageView {
    init(size: CGFloat = 16) {
        super.init(frame: CGRect(x: 0, y: 0, width: size, height: size))
        contentMode = .scaleAspectFit
        tintColor = .r4(\.muted)
        isAccessibilityElement = true
        translatesAutoresizingMaskIntoConstraints = false
        widthAnchor.constraint(equalToConstant: size).isActive = true
        heightAnchor.constraint(equalToConstant: size).isActive = true
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(_ agent: AgentKind, tint: UIColor = .r4(\.muted)) {
        image = UIImage(named: agent.markAsset)
        tintColor = tint
        accessibilityLabel = agent.displayName
    }
}

struct AgentMark: View {
    let agent: AgentKind
    var size: CGFloat = 16
    var tint: Color = .r4(\.muted)

    var body: some View {
        Image(agent.markAsset)
            .renderingMode(agent.keepsOwnColor ? .original : .template)
            .resizable()
            .scaledToFit()
            .frame(width: size, height: size)
            .foregroundStyle(tint)
            .accessibilityLabel(agent.displayName)
    }
}
