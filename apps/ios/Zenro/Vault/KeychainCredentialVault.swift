import Foundation
import Security

/* port of apps/desktop/src-tauri/src/mobile/pair-keychain.rs */
final class KeychainCredentialVault: CredentialVault {
    private let service = "local.zenro.mobile"
    private let account = "pairing-v2"

    func load() throws -> String? {
        if let saved = try read(account) {
            return saved
        }

        return try migrateLegacy()
    }

    func save(record: String) throws {
        try write(record, account: account)
    }

    func clear() throws {
        try delete(account)
    }

    /* the legacy items go only after the v2 write succeeded */
    private func migrateLegacy() throws -> String? {
        guard let origin = try read(LegacyPairingRecord.originAccount) else {
            return nil
        }

        let record = try LegacyPairingRecord.make(origin: origin, token: try read(origin))

        try write(record, account: account)

        for legacy in [LegacyPairingRecord.originAccount, origin] {
            do {
                try delete(legacy)
            } catch {
                CoreLog.logger.error("legacy keychain cleanup failed")
            }
        }

        return record
    }

    private func read(_ name: String) throws -> String? {
        var query = identity(name)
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

    private func write(_ text: String, account name: String) throws {
        let value: [String: Any] = [
            kSecValueData as String: Data(text.utf8),
            kSecAttrAccessible as String: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
        ]
        let updated = SecItemUpdate(identity(name) as CFDictionary, value as CFDictionary)

        if updated == errSecSuccess {
            return
        }

        guard updated == errSecItemNotFound else {
            throw KeychainStatus.vaultError(updated, action: "write")
        }

        let added = SecItemAdd(identity(name).merging(value) { _, new in new } as CFDictionary, nil)

        guard added == errSecSuccess else {
            throw KeychainStatus.vaultError(added, action: "write")
        }
    }

    private func delete(_ name: String) throws {
        let status = SecItemDelete(identity(name) as CFDictionary)

        guard status == errSecSuccess || status == errSecItemNotFound else {
            throw KeychainStatus.vaultError(status, action: "clear")
        }
    }

    private func identity(_ name: String) -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: name,
        ]
    }
}
