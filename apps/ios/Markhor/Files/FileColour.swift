import Foundation
import UIKit

/* colours a loaded file once; the view only reads */
enum FileColour {
    static let tabWidth = "    "

    static func expandTabs(_ line: String) -> String {
        line.replacingOccurrences(of: "\t", with: tabWidth)
    }

    static func language(_ path: String) -> String? {
        let ext = (path as NSString).pathExtension

        return ext.isEmpty ? nil : ext
    }

    static func lines(_ body: FileBody, path: String) -> [AttributedString] {
        guard case .text(let lines, _) = body else {
            return []
        }

        let plain = lines.map(expandTabs)
        let spans = ChatCodeColour.spans(plain.joined(separator: "\n"), language: language(path))
        let perLine = split(spans, over: plain)
        let font = R4Font.mono(12)

        return plain.indices.map { index in
            let line = plain[index].isEmpty ? " " : plain[index]
            let styled = ChatCodeColour.attributed(line, spans: perLine[index], font: font)

            return attributed(styled, fallback: line)
        }
    }

    /* spans arrive sorted; a span may cross lines */
    static func split(_ spans: [CodeSpan], over lines: [String]) -> [[CodeSpan]] {
        var result = [[CodeSpan]](repeating: [], count: lines.count)
        var first = 0
        var lineStart: UInt32 = 0

        for (index, line) in lines.enumerated() {
            let lineEnd = lineStart + UInt32(line.utf16.count)

            while first < spans.count, spans[first].end <= lineStart {
                first += 1
            }

            var next = first

            while next < spans.count, spans[next].start < lineEnd {
                let span = spans[next]
                result[index].append(CodeSpan(start: max(span.start, lineStart) - lineStart, end: min(span.end, lineEnd) - lineStart, kind: span.kind))
                next += 1
            }

            lineStart = lineEnd + 1
        }

        return result
    }

    private static func attributed(_ text: NSAttributedString, fallback: String) -> AttributedString {
        do {
            return try AttributedString(text, including: \.uiKit)
        } catch {
            NSLog("Files: colour conversion failed")
            return AttributedString(fallback)
        }
    }
}
