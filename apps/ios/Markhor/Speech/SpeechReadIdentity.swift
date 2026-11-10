enum SpeechReadIdentity {
    static func isCurrent(_ finished: ObjectIdentifier, _ current: ObjectIdentifier?) -> Bool {
        finished == current
    }
}
