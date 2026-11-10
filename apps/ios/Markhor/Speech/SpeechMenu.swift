import UIKit

@MainActor
enum SpeechMenu {
    static func action(key: String, body: RowBody) -> UIAction? {
        let reader = SpeechReader.shared

        guard reader.available, let text = SpeechText.of(body) else {
            return nil
        }

        let reading = reader.speakingKey == key
        let title = reading ? "Stop reading" : "Read aloud"
        let action = UIAction(title: title, image: UIImage(systemName: reading ? "stop.circle" : "speaker.wave.2")) { _ in
            if reading { reader.stop() } else { reader.toggle(key: key, text: text) }
        }

        action.subtitle = reading ? nil : reader.problem
        action.accessibilityLabel = reading ? "Stop reading this message" : "Read this message aloud"

        return action
    }
}
