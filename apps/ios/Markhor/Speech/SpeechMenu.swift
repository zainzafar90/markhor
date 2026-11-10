import UIKit

/* the Read aloud / Stop reading item for a message */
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
            reader.toggle(key: key, text: text)
        }

        action.accessibilityLabel = reading ? "Stop reading this message" : "Read this message aloud"

        return action
    }
}
