/* Derived from Zeron (MIT, © 2026 Wing) */
import UIKit

final class DeckCardCell: UICollectionViewCell {
    private let panel = UIView()
    private let dot = DeckProjectMark()
    private let project = UILabel()
    private let machine = DeckMachineButton()
    private let time = UILabel()
    private let title = UILabel()
    private let ring = StatusRingView()
    private let status = UILabel()
    private let steps = DeckStepsBar()
    private let mark = AgentMarkView(size: 16)
    private let detail = UILabel()
    private let failure = UILabel()
    private let review = DeckReviewChip()
    private let markTop = AgentMarkView(size: 16)
    private var isOpen = false

    override init(frame: CGRect) {
        super.init(frame: frame)
        panel.layer.borderWidth = 1 / UIScreen.main.scale
        panel.translatesAutoresizingMaskIntoConstraints = false
        contentView.addSubview(panel)
        build()
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: DeckCardCell, _) in
            cell.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var isHighlighted: Bool {
        didSet { applyTheme() }
    }

    func configure(_ card: InboxCard, shelved: Bool, nowMs: Int64, open: Bool = false) {
        isOpen = open
        project.text = card.projectName ?? "No project"
        machine.configure(serverName: card.serverName)
        dot.configure(projectId: card.projectId, name: card.projectName)
        time.text = ElapsedText.short(sinceMs: card.waitingSinceMs ?? card.activeAtMs, nowMs: nowMs)
        title.text = card.title
        title.font = R4Font.ui(15, card.unread ? .semibold : .medium, style: .body)
        let tasks = Int(card.backgroundTasks)
        let shown = ChatBackgroundRules.markStatus(card.status, tasks: tasks)

        ring.configure(status: shown, steps: (card.stepsDone, card.stepsTotal), shelved: shelved && tasks == 0)
        status.text = shelved && tasks == 0 ? "Shelved" : shown.word
        steps.configure(done: card.stepsDone, total: card.stepsTotal)
        mark.configure(card.agent)
        markTop.configure(card.agent)

        let line = DeckCardDetail.make(for: card)
        let reviewing = line?.showsReview == true

        /* failed reasons wrap below the status */
        let failed = card.status == .failed && line != nil

        failure.attributedText = failed ? DeckCardDetail.body(for: card)?.text : nil
        failure.isHidden = !failed
        detail.attributedText = line?.text
        detail.isHidden = line == nil || failed
        review.isHidden = !reviewing
        markTop.isHidden = !reviewing
        mark.isHidden = reviewing
        panel.alpha = shelved ? 0.7 : 1
        accessibilityLabel = DeckCardSpeech.label(for: card)
        accessibilityTraits = .button
        isAccessibilityElement = true
        applyTheme()
    }

    private func build() {
        let top = row([dot, project, machine, UIView(), markTop, time], spacing: 6)
        let state = row([ring, status, detail, steps, UIView(), review, mark], spacing: 8)

        project.font = R4Font.ui(13, .regular, style: .footnote)
        time.font = R4Font.mono(12, .regular, style: .footnote)
        status.font = R4Font.ui(13, .regular, style: .footnote)
        title.numberOfLines = 2
        detail.setContentHuggingPriority(.defaultLow, for: .horizontal)
        detail.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        status.setContentCompressionResistancePriority(.required, for: .horizontal)
        state.setCustomSpacing(4, after: status)

        failure.numberOfLines = 3
        failure.isHidden = true

        let stack = UIStackView(arrangedSubviews: [top, title, state, failure])
        stack.axis = .vertical
        stack.spacing = 6
        stack.translatesAutoresizingMaskIntoConstraints = false
        panel.addSubview(stack)

        NSLayoutConstraint.activate([
            panel.topAnchor.constraint(equalTo: contentView.topAnchor, constant: 3),
            panel.bottomAnchor.constraint(equalTo: contentView.bottomAnchor, constant: -3),
            panel.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            panel.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),
            stack.topAnchor.constraint(equalTo: panel.topAnchor, constant: 11),
            stack.bottomAnchor.constraint(equalTo: panel.bottomAnchor, constant: -11),
            stack.leadingAnchor.constraint(equalTo: panel.leadingAnchor, constant: 14),
            stack.trailingAnchor.constraint(equalTo: panel.trailingAnchor, constant: -14),
        ])
    }

    private func row(_ views: [UIView], spacing: CGFloat) -> UIStackView {
        let stack = UIStackView(arrangedSubviews: views)
        stack.alignment = .center
        stack.spacing = spacing
        return stack
    }

    private func applyTheme() {
        let radii = R4Theme.radii
        panel.layer.cornerRadius = radii.card
        panel.backgroundColor = isHighlighted ? .r4(\.raised) : .r4(\.card)
        panel.layer.borderColor = UIColor.r4(isOpen ? \.accent : \.line).resolvedColor(with: traitCollection).cgColor
        project.textColor = .r4(\.muted)
        time.textColor = .r4(\.faint)
        title.textColor = .r4(\.text)
        status.textColor = .r4(\.muted)
    }
}
