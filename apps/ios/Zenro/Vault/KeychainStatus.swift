import Foundation
import Security

/* codes carry no secrets; only decode failures are permanent */
enum KeychainStatus {
    static func vaultError(_ status: OSStatus, action: String) -> VaultError {
        let reason = "keychain \(action) failed (code \(status))"

        switch status {
        case errSecDecode:
            return .Corrupt(reason: reason)
        default:
            return .Transient(reason: reason)
        }
    }
}
