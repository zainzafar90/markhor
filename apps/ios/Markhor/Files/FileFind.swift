import SwiftUI

struct FindMatch: Equatable {
    let line: Int
    let start: Int
}

/* plain substring find over loaded lines */
enum FileFind {
    static let maxMatches = 5_000

    static func matches(in lines: [String], query: String) -> [FindMatch] {
        guard !query.isEmpty else {
            return []
        }

        var found: [FindMatch] = []

        for (index, line) in lines.enumerated() {
            var from = line.startIndex

            while found.count < maxMatches,
                let range = line.range(of: query, options: .caseInsensitive, range: from..<line.endIndex) {
                found.append(FindMatch(line: index, start: line.distance(from: line.startIndex, to: range.lowerBound)))
                from = range.upperBound
            }

            if found.count >= maxMatches {
                break
            }
        }

        return found
    }

    static let first = 0

    /* x aligns the match start's fraction of the line with the viewport's */
    static func anchor(for match: FindMatch, lines: [String]) -> UnitPoint {
        guard lines.indices.contains(match.line), !lines[match.line].isEmpty else {
            return .center
        }

        let fraction = Double(match.start) / Double(lines[match.line].count)

        return UnitPoint(x: min(max(fraction, 0), 1), y: 0.5)
    }

    static func next(_ current: Int, of count: Int) -> Int {
        count == 0 ? 0 : (current + 1) % count
    }

    static func previous(_ current: Int, of count: Int) -> Int {
        count == 0 ? 0 : (current - 1 + count) % count
    }

    static func countText(query: String, count: Int, active: Int) -> String {
        if query.isEmpty {
            return ""
        }

        return count == 0 ? "No matches" : "\(active + 1) of \(count)"
    }
}
