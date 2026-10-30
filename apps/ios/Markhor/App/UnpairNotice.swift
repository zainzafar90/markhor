extension ConnectionState {
    var isPaired: Bool {
        self != .unpaired && self != .connecting
    }
}

enum UnpairNotice {
    /* also a cold start the server rejects */
    static func shows(next: ConnectionState, hadPairing: Bool, leftByChoice: Bool) -> Bool {
        next == .unpaired && hadPairing && !leftByChoice
    }
}
