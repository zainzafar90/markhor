import AVFoundation

/* one read at a time */
@MainActor
final class SpeechReader: NSObject, AVSpeechSynthesizerDelegate {
    static let shared = SpeechReader()

    private let synthesizer = AVSpeechSynthesizer()
    private(set) var speakingKey: String?
    private(set) var problem: String?
    private var current: AVSpeechUtterance?

    var available: Bool { !AVSpeechSynthesisVoice.speechVoices().isEmpty }

    override private init() {
        super.init()
        synthesizer.delegate = self
    }

    func toggle(key: String, text: String) {
        let wasSpeaking = speakingKey == key

        stop()

        guard !wasSpeaking else {
            return
        }

        do {
            try AVAudioSession.sharedInstance().setCategory(.playback, mode: .spokenAudio)
        } catch {
            problem = "Read aloud is not available right now."
            return
        }

        problem = nil

        let utterance = AVSpeechUtterance(string: text)

        current = utterance
        speakingKey = key
        synthesizer.speak(utterance)
    }

    func stop() {
        speakingKey = nil
        current = nil
        synthesizer.stopSpeaking(at: .immediate)
    }

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) {
        let finished = ObjectIdentifier(utterance)

        Task { @MainActor in
            guard SpeechReadIdentity.isCurrent(finished, self.current.map(ObjectIdentifier.init)) else {
                return
            }

            self.speakingKey = nil
            self.current = nil
        }
    }
}
