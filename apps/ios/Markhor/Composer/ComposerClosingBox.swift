import UIKit

/* recap, question and up to two replies */
final class ComposerClosingBox: UIView {
    var reply: (String, Int) -> Void = { _, _ in }
    private let recap = UILabel()
    private let question = UILabel()
    private let buttons = UIStackView()
    private let column = UIStackView()

    init() {
        super.init(frame: .zero)
        recap.font = R4Font.ui(14, .regular, style: .subheadline)
        recap.numberOfLines = 0
        question.font = R4Font.ui(15, .semibold, style: .callout)
        question.numberOfLines = 0
        buttons.spacing = 8
        buttons.alignment = .fill
        buttons.distribution = .fillEqually
        column.axis = .vertical
        column.spacing = 8
        column.alignment = .fill

        for part in [recap, question, buttons] {
            column.addArrangedSubview(part)
        }

        column.pin(to: self, top: 12, bottom: 12, side: 12)
        layer.borderWidth = 1 / UIScreen.main.scale
        layer.cornerRadius = R4Theme.radii.composer
        isHidden = true
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ComposerClosingBox, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ closing: ClosingBox?) {
        guard let closing else {
            isHidden = true

            return
        }

        recap.text = closing.recap
        question.text = closing.question
        question.isHidden = closing.question == nil
        buttons.arrangedSubviews.forEach { $0.removeFromSuperview() }
        buttons.isHidden = closing.replies.isEmpty

        for (index, item) in closing.replies.enumerated() {
            let chip = ComposerChipButton(title: item.text)

            chip.addAction(UIAction { [weak self] _ in
                Haptics.tick()
                self?.reply(closing.blockId, index)
            }, for: .touchUpInside)
            buttons.addArrangedSubview(chip)
        }

        isHidden = false
    }

    private func recolor() {
        recap.textColor = .r4(\.muted)
        question.textColor = .r4(\.text)
        backgroundColor = .r4(\.panel)
        layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
    }
}
