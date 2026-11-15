import UIKit

/* one status line under latest content */
final class ChatStatusLineCell: UICollectionViewCell {
    private let mark = ChatWaitMark()
    private let state = UILabel()
    private let tasks = UILabel()
    private let chevron = UIImageView()
    private let button = UIControl()
    private var open: (() -> Void)?
    private var line: (() -> ChatWaitLine?)?
    private var shown: ChatWaitLine?
    private var ticking: Task<Void, Never>?
    private var running = 0
    private var wakeup: UInt64?
    private var listed = false

    override init(frame: CGRect) {
        super.init(frame: frame)

        let digits = UIFont.monospacedDigitSystemFont(ofSize: 14, weight: .regular)

        state.font = UIFontMetrics(forTextStyle: .subheadline).scaledFont(for: digits)
        tasks.font = R4Font.ui(14, .regular, style: .subheadline)
        [state, tasks].forEach {
            $0.numberOfLines = 1
            $0.setContentHuggingPriority(.required, for: .horizontal)
        }
        state.lineBreakMode = .byTruncatingTail
        state.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        tasks.setContentCompressionResistancePriority(.required, for: .horizontal)
        chevron.image = LucideIcon.chevronRight.image
        chevron.setContentHuggingPriority(.required, for: .horizontal)
        chevron.widthAnchor.constraint(equalToConstant: 12).isActive = true
        chevron.heightAnchor.constraint(equalToConstant: 12).isActive = true

        let row = UIStackView(arrangedSubviews: [mark, state, tasks, chevron, UIView()])

        row.spacing = 6
        row.alignment = .center
        row.isUserInteractionEnabled = false
        row.pin(to: button, top: 4, bottom: 4, side: 0)
        button.heightAnchor.constraint(equalToConstant: 36).isActive = true
        button.isAccessibilityElement = true
        button.addTarget(self, action: #selector(tapped), for: .touchUpInside)
        button.pin(to: contentView, top: 2, bottom: 2)
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: ChatStatusLineCell, _) in
            cell.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(line: @escaping () -> ChatWaitLine?, running: Int, wakeup: UInt64?, open: @escaping () -> Void) {
        self.line = line
        self.running = running
        self.wakeup = wakeup
        self.open = open

        let listed = backgroundText != nil

        button.isUserInteractionEnabled = listed
        tasks.isHidden = !listed
        chevron.isHidden = !listed
        button.accessibilityTraits = listed ? .button : .staticText
        refresh(animated: false)
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        ticking?.cancel()
        ticking = nil

        guard window != nil else {
            return
        }

        ticking = Task { @MainActor [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(nanoseconds: 1_000_000_000)
                self?.refresh(animated: true)
            }
        }
    }

    private var backgroundText: String? {
        ChatBackgroundRules.lineText(running: running, wakeup: wakeup, now: ChatBackgroundRules.nowMs())
    }

    private func refresh(animated: Bool) {
        let next = line?()
        let words = [state.text, next?.text].compactMap { $0 }
        let crossfade = animated && !UIAccessibility.isReduceMotionEnabled && shown?.tone == .accent && next?.tone == .accent && words.count == 2 && words[0] != words[1]

        shown = next
        mark.isHidden = !(next?.marked ?? false)
        let background = backgroundText

        tasks.text = next == nil ? background : background.map { "\u{00B7} \($0)" }
        state.isHidden = next == nil
        applyTheme()

        let change = { self.state.text = next?.text }

        if crossfade {
            UIView.transition(with: state, duration: 0.15, options: .transitionCrossDissolve, animations: change)
        } else {
            change()
        }

        /* words rotate; the spoken label must not */
        let spoken = next == nil ? nil : "Waiting for the agent"
        let list = background.map { "\($0), opens the list" }

        button.accessibilityLabel = [spoken, list].compactMap { $0 }.joined(separator: ", ")
    }

    @objc private func tapped() {
        open?()
    }

    private func applyTheme() {
        state.textColor = shown?.tone == .accent ? .r4(\.accent) : .r4(\.muted)
        tasks.textColor = shown == nil ? .r4(\.muted) : .r4(\.accent)
        chevron.tintColor = .r4(\.faint)
    }
}
