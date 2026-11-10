/* Tokens make stale permission callbacks harmless. */
struct ComposerDictationGate {
    private var token = 0
    private(set) var isStarting = false

    mutating func begin() -> Int? {
        guard !isStarting else {
            return nil
        }

        token += 1
        isStarting = true

        return token
    }

    func accepts(_ candidate: Int) -> Bool {
        isStarting && candidate == token
    }

    mutating func finish() {
        isStarting = false
    }

    mutating func cancel() {
        token += 1
        isStarting = false
    }
}
