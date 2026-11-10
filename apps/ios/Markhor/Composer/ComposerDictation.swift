import AVFoundation
import Speech
import os
import UIKit

/* One audio engine, released on every stop. No timers. */
@MainActor
final class ComposerDictation {
    var onTranscript: (String) -> Void = { _ in }
    var onChange: (_ listening: Bool, _ message: String?) -> Void = { _, _ in }
    private let engine = AVAudioEngine()
    private var recognizer: SFSpeechRecognizer?
    private var request: SFSpeechAudioBufferRecognitionRequest?
    private var task: SFSpeechRecognitionTask?
    private var observers: [NSObjectProtocol] = []
    private static let log = Logger(subsystem: "local.markhor.mobile", category: "dictation")
    private var gate = ComposerDictationGate()
    private(set) var isListening = false

    func toggle() {
        isListening || gate.isStarting ? stop(message: nil) : begin()
    }

    func stop(message: String?) {
        gate.cancel()

        guard isListening else {
            return
        }

        isListening = false
        release()
        onChange(false, message)
    }

    private func begin() {
        guard let token = gate.begin() else {
            return
        }

        SFSpeechRecognizer.requestAuthorization { [weak self] status in
            Task { @MainActor in self?.speechAnswered(status, token) }
        }
    }

    private func fail(_ message: String) {
        gate.finish()
        onChange(false, message)
    }

    private func speechAnswered(_ status: SFSpeechRecognizerAuthorizationStatus, _ token: Int) {
        guard gate.accepts(token) else {
            return
        }

        switch status {
        case .authorized:
            AVAudioApplication.requestRecordPermission { [weak self] granted in
                Task { @MainActor in self?.micAnswered(granted, token) }
            }
        case .denied, .restricted:
            fail("Dictation is off. Turn on Speech Recognition for Markhor in Settings.")
        default:
            fail("Dictation needs permission to use speech recognition.")
        }
    }

    private func micAnswered(_ granted: Bool, _ token: Int) {
        guard gate.accepts(token) else {
            return
        }

        guard granted else {
            return fail("Dictation is off. Turn on the microphone for Markhor in Settings.")
        }

        guard let recognizer = SFSpeechRecognizer(locale: .current), recognizer.isAvailable else {
            return fail("Speech recognition is not available right now. Try again later.")
        }

        guard recognizer.supportsOnDeviceRecognition else {
            return fail("Dictation on this phone needs on-device speech for your language.")
        }

        do {
            try listen(with: recognizer)
        } catch {
            release()
            fail("Could not start the microphone. Check that no call or recording is using it.")
        }
    }

    private func listen(with recognizer: SFSpeechRecognizer) throws {
        let request = SFSpeechAudioBufferRecognitionRequest()
        let session = AVAudioSession.sharedInstance()

        request.requiresOnDeviceRecognition = true
        request.shouldReportPartialResults = true
        try session.setCategory(.record, mode: .measurement, options: .duckOthers)
        try session.setActive(true, options: .notifyOthersOnDeactivation)

        let input = engine.inputNode

        input.installTap(onBus: 0, bufferSize: 1024, format: input.outputFormat(forBus: 0)) { buffer, _ in
            request.append(buffer)
        }
        engine.prepare()
        try engine.start()
        self.recognizer = recognizer
        self.request = request
        task = recognizer.recognitionTask(with: request) { [weak self] result, error in
            let text = result?.bestTranscription.formattedString
            let final = result?.isFinal == true

            Task { @MainActor in self?.heard(text, final: final, failed: error != nil) }
        }
        observe()
        gate.finish()
        isListening = true
        onChange(true, nil)
    }

    private func heard(_ text: String?, final: Bool, failed: Bool) {
        guard isListening else {
            return
        }

        text.map(onTranscript)

        if final {
            stop(message: nil)
        } else if failed {
            stop(message: "Dictation stopped. Tap the microphone to try again.")
        }
    }

    private func observe() {
        let center = NotificationCenter.default
        let stops: [(Notification.Name, String)] = [
            (AVAudioSession.interruptionNotification, "Dictation paused by another app or call."),
            (.AVAudioEngineConfigurationChange, "Dictation stopped because the microphone changed."),
            (UIApplication.didEnterBackgroundNotification, ""),
        ]

        observers = stops.map { name, message in
            center.addObserver(forName: name, object: nil, queue: .main) { [weak self] _ in
                Task { @MainActor in self?.stop(message: message.isEmpty ? nil : message) }
            }
        }
    }

    private func release() {
        observers.forEach(NotificationCenter.default.removeObserver)
        observers = []

        if engine.isRunning {
            engine.stop()
        }

        engine.inputNode.removeTap(onBus: 0)
        request?.endAudio()
        task?.cancel()
        task = nil
        request = nil
        recognizer = nil
        do {
            try AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
        } catch {
            Self.log.error("audio session release failed: \(error.localizedDescription)")
        }
    }

    deinit {
        observers.forEach(NotificationCenter.default.removeObserver)
    }
}
