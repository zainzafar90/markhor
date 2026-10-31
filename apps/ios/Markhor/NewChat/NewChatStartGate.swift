/* one Start per sheet, ever */
struct NewChatStartGate {
    private(set) var busy = false

    mutating func begin() -> Bool {
        guard !busy else {
            return false
        }

        busy = true

        return true
    }

    /* only a failed start frees the form */
    mutating func release() {
        busy = false
    }
}
