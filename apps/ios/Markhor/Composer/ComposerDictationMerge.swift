import Foundation

struct DictationMerge {
    let text: String
    /* UTF-16 offset, as UITextView.selectedRange uses */
    let caret: Int

    static func apply(prefix: String, suffix: String, transcript: String) -> DictationMerge {
        let spoken = transcript.trimmingCharacters(in: .whitespacesAndNewlines)

        guard !spoken.isEmpty else {
            return DictationMerge(text: prefix + suffix, caret: prefix.utf16.count)
        }

        let head = prefix + (needsGap(after: prefix.last) ? " " : "") + spoken
        let tail = needsGap(before: suffix.first) ? " " + suffix : suffix

        return DictationMerge(text: head + tail, caret: head.utf16.count)
    }

    private static func needsGap(after last: Character?) -> Bool {
        last.map { !$0.isWhitespace } ?? false
    }

    private static func needsGap(before first: Character?) -> Bool {
        first.map { !$0.isWhitespace } ?? false
    }
}
