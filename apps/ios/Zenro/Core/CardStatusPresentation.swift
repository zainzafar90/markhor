import UIKit

extension CardStatus {
    /* same words as STATUS_WORD in chat-status.ts */
    var word: String {
        switch self {
        case .queued: "Queued"
        case .working: "Working"
        case .needsYou: "Needs you"
        case .done: "Done"
        case .failed: "Failed"
        case .stopped: "Stopped"
        case .idle: "Idle"
        }
    }

    var tone: UIColor {
        switch self {
        case .working: .r4(\.working)
        case .needsYou: .r4(\.needsYou)
        case .done: .r4(\.done)
        case .failed: .r4(\.failed)
        case .queued, .stopped, .idle: .r4(\.muted)
        }
    }
}

extension ConnectionState {
    var word: String {
        switch self {
        case .connected: "Connected"
        case .connecting: "Connecting"
        case .reconnecting: "Reconnecting"
        case .offline: "Offline"
        case .suspended: "Paused"
        case .unpaired: "Not paired"
        }
    }

    var dot: UIColor {
        switch self {
        case .connected: .r4(\.done)
        case .connecting, .reconnecting: .r4(\.needsYou)
        case .offline: .r4(\.failed)
        case .suspended, .unpaired: .r4(\.faint)
        }
    }
}
