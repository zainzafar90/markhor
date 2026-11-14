import Foundation

enum ChatCodeRules {
    /* the fence's first word in lower case; nil when it has none */
    static func languageLabel(_ info: String?) -> String? {
        let word = info?.split(whereSeparator: \.isWhitespace).first.map(String.init)?.lowercased()

        guard let word, !word.isEmpty else {
            return nil
        }

        return word
    }

    /* one closing newline is the fence's, not the code's */
    static func trimmed(_ code: String) -> String {
        code.hasSuffix("\n") ? String(code.dropLast()) : code
    }
}
