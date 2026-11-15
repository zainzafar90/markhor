import Foundation

/* what the status line says right now */
struct ChatWaitLine: Equatable {
    enum Tone {
        case accent
        case muted
    }

    let text: String
    let tone: Tone
    let marked: Bool
}

/* turn and thought times, kept locally */
struct ChatWaitClock {
    private var turn: String?
    private var started = Date()
    private var thinkStarted: Date?
    private var thinkChanged = Date()
    private var thinkSize: UInt64 = 0
    private var compactStarted = Date()
    private(set) var state: WaitState = .none

    mutating func observe(_ next: WaitState, now: Date = Date()) {
        if case .compacting = next, !isCompacting {
            compactStarted = now
        }

        state = next

        switch next {
        case .none, .queued:
            turn = nil
            thinkStarted = nil
        case .word(let id):
            begin(id, now)
            thinkStarted = nil
        case .thinking(let id, let size):
            begin(id, now)
            think(size, now)
        case .compacting(let id):
            begin(id, now)
            thinkStarted = nil
        }
    }

    func line(now: Date = Date(), reduceMotion: Bool) -> ChatWaitLine? {
        let elapsed = max(0, now.timeIntervalSince(started))

        switch state {
        case .none:
            return nil
        case .queued:
            return ChatWaitLine(text: "Queued", tone: .muted, marked: false)
        case .word(let id):
            return ChatWaitLine(text: waitWord(turn: id, elapsedMs: UInt64(elapsed * 1000), reduceMotion: reduceMotion), tone: .accent, marked: true)
        case .compacting:
            let seconds = UInt64(max(0, now.timeIntervalSince(compactStarted)))

            return ChatWaitLine(text: compactingLine(elapsedS: seconds), tone: .muted, marked: true)
        case .thinking:
            let idle = max(0, now.timeIntervalSince(thinkChanged))
            let thought = thinkStarted.map { max(0, thinkChanged.timeIntervalSince($0)) } ?? 0
            let text = thinkingLine(elapsedS: UInt64(elapsed), thoughtS: UInt64(thought.rounded()), idleMs: UInt64(idle * 1000))

            return ChatWaitLine(text: text, tone: .muted, marked: true)
        }
    }

    private var isCompacting: Bool {
        if case .compacting = state {
            return true
        }

        return false
    }

    private mutating func begin(_ id: String, _ now: Date) {
        guard turn != id else {
            return
        }

        turn = id
        started = now
    }

    private mutating func think(_ size: UInt64, _ now: Date) {
        if thinkStarted == nil {
            thinkStarted = now
            thinkChanged = now
            thinkSize = size
        } else if size != thinkSize {
            thinkSize = size
            thinkChanged = now
        }
    }
}
