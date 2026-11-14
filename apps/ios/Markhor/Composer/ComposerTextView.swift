import UIKit

final class ComposerTextView: UITextView {
    private let placeholder = UILabel()

    var placeholderText = "Message" {
        didSet { placeholder.text = placeholderText }
    }
    private let maxLines: CGFloat = 6

    init() {
        super.init(frame: .zero, textContainer: nil)
        font = R4Font.ui(16, .regular)
        adjustsFontForContentSizeCategory = true
        backgroundColor = .clear
        autocorrectionType = .no
        autocapitalizationType = .none
        textContainerInset = UIEdgeInsets(top: 8, left: 6, bottom: 8, right: 4)
        textContainer.lineFragmentPadding = 0
        placeholder.text = "Message"
        placeholder.font = font
        placeholder.adjustsFontForContentSizeCategory = true
        placeholder.numberOfLines = 1
        placeholder.lineBreakMode = .byTruncatingTail
        placeholder.translatesAutoresizingMaskIntoConstraints = false
        addSubview(placeholder)
        NSLayoutConstraint.activate([
            placeholder.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 6),
            placeholder.topAnchor.constraint(equalTo: topAnchor, constant: 8),
            placeholder.widthAnchor.constraint(equalTo: widthAnchor, constant: -10),
        ])
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ComposerTextView, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var intrinsicContentSize: CGSize {
        let fitting = sizeThatFits(CGSize(width: bounds.width > 0 ? bounds.width : 280, height: .greatestFiniteMagnitude))
        let line = (font?.lineHeight ?? 20)
        let cap = line * maxLines + textContainerInset.top + textContainerInset.bottom

        isScrollEnabled = fitting.height > cap

        return CGSize(width: UIView.noIntrinsicMetric, height: max(min(fitting.height, cap), line + 16))
    }

    override var text: String! {
        didSet { refresh() }
    }

    func refresh() {
        placeholder.isHidden = !text.isEmpty
        invalidateIntrinsicContentSize()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        invalidateIntrinsicContentSize()
    }

    private func recolor() {
        textColor = .r4(\.text)
        placeholder.textColor = .r4(\.faint)
        tintColor = .r4(\.text)
    }
}
