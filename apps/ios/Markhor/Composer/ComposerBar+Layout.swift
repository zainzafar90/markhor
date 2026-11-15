import UIKit

extension ComposerBar {
    func build() {
        attach.setImage(LucideIcon.plus.image(size: 22), for: .normal)
        attach.accessibilityLabel = "Attach"
        bottomRow.alignment = .center
        bottomRow.spacing = 8

        let spacer = UIView()

        spacer.setContentHuggingPriority(UILayoutPriority(1), for: .horizontal)
        spacer.setContentCompressionResistancePriority(UILayoutPriority(1), for: .horizontal)
        [attach, model, modeChip, spacer, mic, send].forEach(bottomRow.addArrangedSubview)
        quick.isHidden = true
        strip.alignLeading(to: field.textContainerInset.left)

        let inner = UIStackView(arrangedSubviews: [quick, strip, field, mentions, bottomRow])

        inner.axis = .vertical
        inner.spacing = 4
        inner.pin(to: surface.content, top: 8, bottom: 8, side: 8)

        let column = UIStackView(arrangedSubviews: [noticeLabel, setAside, queue, closing, cacheNotice, artifacts, surface])

        column.axis = .vertical
        column.spacing = 8
        column.pin(to: self, top: 6, bottom: 8, side: GlassMetrics.edgeInset)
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

    func dropMention(_ path: String) {
        stopDictation()
        let text = removeMention(text: field.text ?? "", path: path)

        field.text = text
        field.refresh()
        mentions.show(text: text)
        actions.edit(text)
    }
}
