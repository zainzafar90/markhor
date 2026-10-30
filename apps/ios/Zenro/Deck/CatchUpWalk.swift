import Foundation

/* the stops are frozen when Catch up starts; the list may move under them */
struct CatchUpWalk {
    let stops: [AwayStop]
    private(set) var index = 0

    init(stops: [AwayStop]) {
        self.stops = stops
    }

    var current: AwayStop? {
        stops.indices.contains(index) ? stops[index] : nil
    }

    var position: String {
        "\(min(index + 1, stops.count)) of \(stops.count)"
    }

    var isLast: Bool {
        index >= stops.count - 1
    }

    mutating func advance() {
        index += 1
    }
}
