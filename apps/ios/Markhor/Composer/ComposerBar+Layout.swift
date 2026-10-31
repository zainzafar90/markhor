import UIKit

extension ComposerBar {
    func build() {
        attach.setImage(LucideIcon.plus.image, for: .normal)
        attach.accessibilityLabel = "Attach"
        attach.widthAnchor.constraint(equalToConstant: 36).isActive = true
        attach.heightAnchor.constraint(equalToConstant: 36).isActive = true
        surface.layer.borderWidth = 1 / UIScreen.main.scale
        surface.layer.cornerRadius = 26
        fieldRow.alignment = .center
        fieldRow.spacing = 4
        fieldRow.addArrangedSubview(attach)
        fieldRow.addArrangedSubview(field)
        fieldRow.addArrangedSubview(send)
        bottomRow.alignment = .center
        bottomRow.spacing = 8
        bottomRow.isHidden = true
        quick.isHidden = true

        let inner = UIStackView(arrangedSubviews: [quick, fieldRow, strip, bottomRow])

        inner.axis = .vertical
        inner.spacing = 4
        inner.pin(to: surface, top: 8, bottom: 8, side: 8)

        let column = UIStackView(arrangedSubviews: [noticeLabel, setAside, queue, surface])

        column.axis = .vertical
        column.spacing = 8
        column.pin(to: self, top: 6, bottom: 8, side: 12)
        queue.layoutMargins = UIEdgeInsets(top: 0, left: 8, bottom: 0, right: 0)
        queue.isLayoutMarginsRelativeArrangement = true
        field.setContentHuggingPriority(.defaultLow, for: .horizontal)
        noticeLabel.font = R4Font.ui(13, .regular, style: .footnote)
        noticeLabel.textColor = .r4(\.needsYou)
        noticeLabel.numberOfLines = 2
        noticeLabel.isHidden = true
        setAside.setTitle("Set them aside and keep sending", for: .normal)
        setAside.setTitleColor(.r4(\.accent), for: .normal)
        setAside.titleLabel?.font = R4Font.ui(13, .regular, style: .footnote)
        setAside.contentHorizontalAlignment = .leading
        setAside.isHidden = true
        arrange(card: false)
    }
}
