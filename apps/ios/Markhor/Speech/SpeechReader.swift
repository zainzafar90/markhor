import AVFoundation

/* one message speaks at a time; state from delegate */
@MainActor
final class SpeechReader: NSObject, AVSpeechSynthesizerDelegate {
    static let shared = SpeechReader()

    private let synthesizer = AVSpeechSynthesizer()
    private(set) var speakingKey: String?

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

        try? AVAudioSession.sharedInstance().setCategory(.playback, mode: .spokenAudio)
        speakingKey = key
        synthesizer.speak(AVSpeechUtterance(string: text))
    }

    func stop() {
        speakingKey = nil
        synthesizer.stopSpeaking(at: .immediate)
    }

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) {
        Task { @MainActor in self.speakingKey = nil }
    }
}
