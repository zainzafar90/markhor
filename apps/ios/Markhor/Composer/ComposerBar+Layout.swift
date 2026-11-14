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

        let inner = UIStackView(arrangedSubviews: [quick, fieldRow, mentions, strip, bottomRow])

        inner.axis = .vertical
        inner.spacing = 4
        inner.pin(to: surface, top: 8, bottom: 8, side: 8)

        let column = UIStackView(arrangedSubviews: [noticeLabel, setAside, queue, closing, artifacts, surface])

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

    /* the draft is saved before the held send goes */
    func edit(_ message: QueuedMessage) {
        let kept = field.text ?? ""

        prefill(kept.isEmpty ? message.text : "\(kept)\n\(message.text)")
        actions.resolveEdited(message.commandId)
    }

    func placeholder(_ next: ComposerState) -> String {
        if next.running, case .off(let reason) = next.steer {
            return ComposerLabels.placeholder(reason: reason)
        }

        return "Message"
    }

    func arrange(card: Bool) {
        bottomRow.isHidden = !card
        strip.alignLeading(to: card ? field.textContainerInset.left : 36 + fieldRow.spacing + field.textContainerInset.left)

        if card {
            fieldRow.arrangedSubviews.filter { $0 !== field }.forEach { $0.removeFromSuperview() }
            [attach, modeChip, model, UIView(), mic, send].forEach(bottomRow.addArrangedSubview)
        } else {
            bottomRow.arrangedSubviews.forEach { $0.removeFromSuperview() }
            fieldRow.insertArrangedSubview(attach, at: 0)
            fieldRow.addArrangedSubview(mic)
            fieldRow.addArrangedSubview(send)
        }
    }

    func dropMention(_ path: String) {
        stopDictation()
        let text = removeMention(text: field.text ?? "", path: path)

        field.text = text
        field.refresh()
        mentions.show(text: text)
        actions.edit(text)
    }
}
