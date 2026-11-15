import Foundation
import os

extension CoreError {
    var userMessage: String {
        switch self {
        case .Invalid(let reason): reason.hasSuffix("Try again.") ? reason : "That did not work: \(reason)"
        case .Unpaired: "This phone was unpaired."
        case .Offline: "No reply from this server. It may have gone through; check before trying again."
        case .Rejected(_, _, let message, _): message.isEmpty ? "The server refused this." : message
        case .Storage: Self.storageMessage
        case .NotPending: "Nothing is waiting on this any more."
        case .Cancelled: ""
        case .RunChanged: "The run changed. Check the chat and try again."
        case .Internal: "Something went wrong inside the app."
        }
    }

    private static var storageMessage: String {
        #if DEBUG && targetEnvironment(simulator)
        "Secure storage failed. This build is unsigned; rebuild without CODE_SIGNING_ALLOWED=NO (apps/ios/README.md)."
        #else
        "Secure storage on this phone failed. Try again."
        #endif
    }

    var logCode: String {
        switch self {
        case .Invalid: "invalid"
        case .Unpaired: "unpaired"
        case .Offline: "offline"
        case .Rejected(let status, let code, _, _): "rejected-\(status)-\(code)"
        case .Storage(let transient, _): transient ? "storage-transient" : "storage-corrupt"
        case .NotPending: "not-pending"
        case .Cancelled: "cancelled"
        case .RunChanged: "run-changed"
        case .Internal: "internal"
        }
    }
}

enum CoreLog {
    static let logger = Logger(subsystem: "local.markhor.mobile", category: "core")

    static func failed(_ call: String, _ error: Error) {
        let code = (error as? CoreError)?.logCode ?? "unknown"

        logger.error("\(call, privacy: .public) failed: \(code, privacy: .public)")
    }
}

func userMessage(for error: Error) -> String {
    (error as? CoreError)?.userMessage ?? "Something went wrong."
}
