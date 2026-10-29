import Foundation

enum AwayText {
    static func row(_ away: AwaySummary) -> String {
        "Away \(away.label) · \(away.stops.count) changed"
    }

    static func detail(_ away: AwaySummary) -> String {
        "\(away.needsYou) need you, \(away.failed) failed"
    }

    static func tag(_ reason: AwayReason) -> String {
        switch reason {
        case .asked: "asked you"
        case .failed: "failed"
        case .finished: "finished"
        case .reported: "agent reported"
        case .back: "back from shelf"
        }
    }
}
