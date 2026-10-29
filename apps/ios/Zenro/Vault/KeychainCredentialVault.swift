import Foundation
import Security

/* port of apps/desktop/src-tauri/src/mobile/pair-keychain.rs */
final class KeychainCredentialVault: CredentialVault {
    private let service = "local.zenro.mobile"
    private let account = "pairing-v2"

    func load() throws -> String? {
        var query = identity()
        query[kSecReturnData as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne

        var found: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &found)

        if status == errSecItemNotFound {
            return nil
        }

        guard status == errSecSuccess else {
            throw KeychainStatus.vaultError(status, action: "read")
        }

        guard let data = found as? Data, let text = String(data: data, encoding: .utf8) else {
            throw VaultError.Corrupt(reason: "The saved pairing is not valid text.")
        }

        return text
    }

    func save(record: String) throws {
        let value: [String: Any] = [
            kSecValueData as String: Data(record.utf8),
            kSecAttrAccessible as String: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
        ]
        let updated = SecItemUpdate(identity() as CFDictionary, value as CFDictionary)

        if updated == errSecSuccess {
            return
        }

        guard updated == errSecItemNotFound else {
            throw KeychainStatus.vaultError(updated, action: "write")
        }

        let added = SecItemAdd(identity().merging(value) { _, new in new } as CFDictionary, nil)

        guard added == errSecSuccess else {
            throw KeychainStatus.vaultError(added, action: "write")
        }
    }

    func clear() throws {
        let status = SecItemDelete(identity() as CFDictionary)

        guard status == errSecSuccess || status == errSecItemNotFound else {
            throw KeychainStatus.vaultError(status, action: "clear")
        }
    }

    private func identity() -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
    }
}
