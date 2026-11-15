import UIKit

/* quiet centred note; covers the page only when it has none */
final class PageStatusView: UIView {
    let retry = UIButton(type: .system)
    private let label = UILabel()
    private let spinner = UIActivityIndicatorView(style: .medium)

    init() {
        super.init(frame: .zero)
        label.font = R4Font.ui(15, .regular, style: .subheadline)
        label.textAlignment = .center
        label.numberOfLines = 0
        retry.setTitle("Reload", for: .normal)
        retry.titleLabel?.font = R4Font.ui(15, .semibold, style: .subheadline)

        let column = UIStackView(arrangedSubviews: [spinner, label, retry])

        column.axis = .vertical
        column.spacing = 12
        column.alignment = .center
        column.translatesAutoresizingMaskIntoConstraints = false
        addSubview(column)
        NSLayoutConstraint.activate([
            column.centerXAnchor.constraint(equalTo: centerXAnchor),
            column.centerYAnchor.constraint(equalTo: centerYAnchor),
            column.leadingAnchor.constraint(greaterThanOrEqualTo: leadingAnchor, constant: 32),
            column.trailingAnchor.constraint(lessThanOrEqualTo: trailingAnchor, constant: -32),
        ])
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: PageStatusView, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    /* playing hides it; every other state says something */
    func show(_ state: PageState) {
        isHidden = state == .playing
        spinner.isHidden = state != .loading
        state == .loading ? spinner.startAnimating() : spinner.stopAnimating()
        retry.isHidden = state == .unavailable || state == .unsupported || state == .loading

        switch state {
        case .loading, .playing: label.text = nil
        case .stopped(let text): label.text = text
        case .unavailable: label.text = "This page is \(PagePlayerRules.unavailableText)"
        case .unsupported: label.text = PagePlayerRules.unsupportedText
        }
    }

    private func recolor() {
        backgroundColor = .r4(\.ground)
        label.textColor = .r4(\.muted)
        retry.tintColor = .r4(\.text)
    }
}
