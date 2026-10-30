/* one Start per sheet: after it succeeds the form can never start again */
struct NewChatStartGate {
    private(set) var busy = false

    mutating func begin() -> Bool {
        guard !busy else {
            return false
        }

        busy = true

        return true
    }

    /* only a failed start frees the form for another try */
    mutating func release() {
        busy = false
    }
}
