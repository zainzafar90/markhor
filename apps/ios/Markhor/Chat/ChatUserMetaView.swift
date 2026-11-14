import UIKit

final class ChatUserMetaView: UIStackView {
    private let mark = AgentMarkView(size: 12)
    private let label = UILabel()

    override init(frame: CGRect) {
        super.init(frame: frame)
        spacing = 4
        alignment = .center
        isAccessibilityElement = true
        label.font = R4Font.ui(12, .regular, style: .caption1)
        label.textColor = .r4(\.muted)
        label.adjustsFontForContentSizeCategory = true
        addArrangedSubview(mark)
        addArrangedSubview(label)
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatUserMetaView, _) in
            view.label.textColor = .r4(\.muted)
        }
    }

    required init(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(agent: AgentKind?, parts: ChatUserMeta.Parts) {
        isHidden = parts.isEmpty
        label.text = parts.text
        accessibilityLabel = parts.speech
        mark.isHidden = agent == nil

        if let agent {
            mark.configure(agent)
        }
    }
}
