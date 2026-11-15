import XCTest
@testable import Markhor

final class ChatWaitClockTests: XCTestCase {
    private let t0 = Date(timeIntervalSince1970: 1_000)

    func testQueuedIsMutedAndUnmarked() {
        var clock = ChatWaitClock()

        clock.observe(.queued, now: t0)

        XCTAssertEqual(clock.line(now: t0, reduceMotion: false), ChatWaitLine(text: "Queued", tone: .muted, marked: false))
    }

    func testAWordIsAccentAndReducedMotionKeepsOne() {
        var clock = ChatWaitClock()

        clock.observe(.word(turn: "a"), now: t0)

        XCTAssertEqual(clock.line(now: t0, reduceMotion: false)?.tone, .accent)
        XCTAssertEqual(clock.line(now: t0.addingTimeInterval(9), reduceMotion: true)?.text, "Working\u{2026}")
    }

    func testThinkingTicksSecondsThenReadsThoughtFor() {
        var clock = ChatWaitClock()

        clock.observe(.word(turn: "a"), now: t0)
        clock.observe(.thinking(turn: "a", size: 5), now: t0.addingTimeInterval(3))
        clock.observe(.thinking(turn: "a", size: 90), now: t0.addingTimeInterval(7))

        XCTAssertEqual(clock.line(now: t0.addingTimeInterval(7.2), reduceMotion: false)?.text, "7s \u{00B7} thinking\u{2026}")
        XCTAssertEqual(clock.line(now: t0.addingTimeInterval(10), reduceMotion: false)?.text, "10s \u{00B7} thought for 4s")
        XCTAssertEqual(clock.line(now: t0.addingTimeInterval(10), reduceMotion: false)?.tone, .muted)
    }

    func testANewTurnRestartsTheElapsedTime() {
        var clock = ChatWaitClock()

        clock.observe(.word(turn: "a"), now: t0)
        clock.observe(.word(turn: "b"), now: t0.addingTimeInterval(50))
        clock.observe(.thinking(turn: "b", size: 1), now: t0.addingTimeInterval(52))

        XCTAssertEqual(clock.line(now: t0.addingTimeInterval(52), reduceMotion: false)?.text, "2s \u{00B7} thinking\u{2026}")
    }

    func testCompactingCountsFromItsOwnStartAndGoesBackToTheWord() {
        var clock = ChatWaitClock()

        clock.observe(.word(turn: "a"), now: t0)
        clock.observe(.compacting(turn: "a"), now: t0.addingTimeInterval(20))

        let line = clock.line(now: t0.addingTimeInterval(32), reduceMotion: false)

        XCTAssertEqual(line?.text, "12s \u{00B7} compacting context\u{2026}")
        XCTAssertEqual(line?.tone, .muted)

        clock.observe(.word(turn: "a"), now: t0.addingTimeInterval(33))

        XCTAssertEqual(clock.line(now: t0.addingTimeInterval(33), reduceMotion: false)?.tone, .accent)
    }

    func testNothingShowsWhenTheTurnEnds() {
        var clock = ChatWaitClock()

        clock.observe(.word(turn: "a"), now: t0)
        clock.observe(.none, now: t0.addingTimeInterval(4))

        XCTAssertNil(clock.line(now: t0.addingTimeInterval(5), reduceMotion: false))
    }
}
