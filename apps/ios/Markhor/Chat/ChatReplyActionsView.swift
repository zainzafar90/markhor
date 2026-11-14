import UIKit

/* Copy and Speak under a finished reply */
final class ChatReplyActionsView: UIStackView {
    static let side = TapArea.minimum
    static let icon: CGFloat = 19

    private let copy = UIButton(type: .system)
    private let speak = UIButton(type: .system)
    private var key = ""
    private var text: String?
    private var spoken: String?

    init() {
        super.init(frame: .zero)
        axis = .horizontal
        spacing = 0
        [copy, speak].forEach { button in
            button.widthAnchor.constraint(equalToConstant: Self.side).isActive = true
            button.heightAnchor.constraint(equalToConstant: Self.side).isActive = true
            button.tintColor = .r4(\.muted)
            addArrangedSubview(button)
        }

        copy.setImage(LucideIcon.copy.image(size: Self.icon), for: .normal)
        copy.accessibilityLabel = "Copy reply"
        copy.addAction(UIAction { [weak self] _ in self?.copied() }, for: .touchUpInside)
        speak.addAction(UIAction { [weak self] _ in self?.toggleSpeech() }, for: .touchUpInside)
        NotificationCenter.default.addObserver(self, selector: #selector(refreshSpeak), name: SpeechReader.didChange, object: nil)
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatReplyActionsView, _) in
            [view.copy, view.speak].forEach { $0.tintColor = .r4(\.muted) }
        }
    }

    required init(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(key: String, body: RowBody) {
        self.key = key
        text = ChatPlainText.of(body)
        spoken = SpeechText.of(body)
        speak.isHidden = spoken == nil || !SpeechReader.shared.available
        copy.setImage(LucideIcon.copy.image(size: Self.icon), for: .normal)
        refreshSpeak()
    }

    @objc private func refreshSpeak() {
        let reading = SpeechReader.shared.speakingKey == key

        speak.setImage((reading ? LucideIcon.volumeOff : .volume).image(size: Self.icon), for: .normal)
        speak.accessibilityLabel = reading ? "Stop reading" : "Read reply aloud"
    }

    private func copied() {
        guard let text else {
            return
        }

        UIPasteboard.general.string = text
        Haptics.tick()
        copy.setImage(LucideIcon.check.image(size: Self.icon), for: .normal)
        UIAccessibility.post(notification: .announcement, argument: "Copied")
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { [weak self] in
            self?.copy.setImage(LucideIcon.copy.image(size: Self.icon), for: .normal)
        }
    }

    private func toggleSpeech() {
        guard let spoken else {
            return
        }

        Haptics.tick()
        SpeechReader.shared.toggle(key: key, text: spoken)
    }
}
