import Foundation

enum ChatSendStateText {
    static func label(_ state: SendState) -> String? {
        switch state {
        /* the status line says Queued */
        case .sending, .queued: nil
        case .steering: "Steering"
        case .failed: "Run failed."
        case .unconfirmed: "Not confirmed."
        case .rejected: "Not sent."
        case .checking: "Checking…"
        case .dispatchUnknown: "May have run."
        case .interrupted: "Run interrupted."
        case .cancelled: "Cancelled."
        case .sent: nil
        }
    }

    /* failed and unconfirmed act in the composer queue */
    static func actions(_ state: SendState) -> [SendResolution] {
        switch state {
        case .sending: [.stop]
        case .interrupted: [.retry]
        case .dispatchUnknown: [.markDone, .sendAsNew, .cancel]
        default: []
        }
    }
}

extension SendResolution {
    var title: String {
        switch self {
        case .retry: "Retry"
        case .markDone: "Mark done"
        case .sendAsNew: "Send again"
        case .cancel: "Cancel"
        case .stop: "Stop"
        case .discard: "Discard"
        }
    }
}
