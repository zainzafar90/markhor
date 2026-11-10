import UIKit

extension ComposerBar {
    func installSuggestions() {
        suggestions.translatesAutoresizingMaskIntoConstraints = false
        addSubview(suggestions)
        NSLayoutConstraint.activate([
            suggestions.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 12),
            suggestions.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -12),
            suggestions.bottomAnchor.constraint(equalTo: topAnchor, constant: -4),
        ])
        suggestions.pick = { [weak self] in self?.apply($0) }
    }

    func textViewDidChangeSelection(_ textView: UITextView) {
        refreshSuggestions()
    }

    /* the list sits outside the bar's bounds */
    override func point(inside point: CGPoint, with event: UIEvent?) -> Bool {
        super.point(inside: point, with: event)
            || (!suggestions.isHidden && suggestions.frame.contains(point))
    }

    private func refreshSuggestions() {
        suggestTask?.cancel()
        suggestTask = nil
        let text = field.text ?? ""
        let caret = min(max(field.selectedRange.location, 0), (text as NSString).length)

        trigger = composerTrigger(text: text, caret: UInt32(caret), composing: field.markedTextRange != nil)

        guard let found = trigger else {
            hideSuggestions()
            return
        }

        if shownTrigger.map({ !$0.sameSpan(as: found) }) ?? true {
            hideSuggestions()
        }

        suggestTask = Task { @MainActor [weak self] in
            do {
                let result = try await self?.actions.suggest(found)

                guard !Task.isCancelled, let result else {
                    return
                }

                self?.suggestions.show(result)
                self?.shownTrigger = found
            } catch {
                CoreLog.failed("suggest", error)
                self?.hideSuggestions()
            }
        }
    }

    private func hideSuggestions() {
        suggestions.hide()
        shownTrigger = nil
    }

    private func apply(_ item: Suggestion) {
        guard let found = trigger else {
            return
        }

        let done = applySuggestion(text: field.text ?? "", found: found, insert: item.insert)

        field.text = done.text
        field.selectedRange = NSRange(location: Int(done.caret), length: 0)
        actions.edit(done.text)
        UIAccessibility.post(notification: .announcement, argument: item.label)
    }
}

extension ComposerTrigger {
    /* same kind and start: results still fit this token */
    func sameSpan(as other: ComposerTrigger) -> Bool {
        kind == other.kind && start == other.start
    }
}
