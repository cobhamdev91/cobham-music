import Foundation
import Security

/// Stores sensitive session credentials (YouTube Music Cookie, ListenBrainz Token) securely in the iOS Keychain,
/// excluded from unencrypted backups, and transparently migrates any legacy `UserDefaults` cookie.
enum KeychainStore {
    private static let service = "com.cobham.music.session"
    private static let cookieAccount = "ytm_cookie"
    private static let savedAccountsKey = "ytm_saved_accounts"
    private static let activeAccountIdKey = "ytm_active_account_id"
    private static let listenBrainzAccount = "listenbrainz_token"
    private static let legacyDefaultsKey = "ytm_cookie"

    static func loadSavedAccounts() -> [SavedGoogleAccount] {
        guard let raw = readItem(account: savedAccountsKey),
              let data = raw.data(using: .utf8),
              let decoded = try? JSONDecoder().decode([SavedGoogleAccount].self, from: data) else {
            return []
        }
        return decoded
    }

    static func saveSavedAccounts(_ accounts: [SavedGoogleAccount]) {
        if accounts.isEmpty {
            deleteItem(account: savedAccountsKey)
            return
        }
        guard let data = try? JSONEncoder().encode(accounts),
              let raw = String(data: data, encoding: .utf8) else {
            return
        }
        saveItem(raw, account: savedAccountsKey)
    }

    static func loadActiveAccountId() -> String? {
        guard let raw = readItem(account: activeAccountIdKey), !raw.isEmpty else {
            return nil
        }
        return raw
    }

    static func saveActiveAccountId(_ id: String?) {
        if let id, !id.isEmpty {
            saveItem(id, account: activeAccountIdKey)
        } else {
            deleteItem(account: activeAccountIdKey)
        }
    }

    static func loadCookie() -> String {
        if let stored = readItem(account: cookieAccount), !stored.isEmpty {
            return stored
        }
        if let legacy = UserDefaults.standard.string(forKey: legacyDefaultsKey), !legacy.isEmpty {
            saveCookie(legacy)
            UserDefaults.standard.removeObject(forKey: legacyDefaultsKey)
            return legacy
        }
        return ""
    }

    static func saveCookie(_ value: String) {
        UserDefaults.standard.removeObject(forKey: legacyDefaultsKey)
        saveItem(value, account: cookieAccount)
    }

    static func loadListenBrainzToken() -> String {
        readItem(account: listenBrainzAccount) ?? ""
    }

    static func saveListenBrainzToken(_ value: String) {
        saveItem(value, account: listenBrainzAccount)
    }

    static func hasValidYoutubeSession(_ cookie: String) -> Bool {
        for part in cookie.split(separator: ";") {
            let trimmed = part.trimmingCharacters(in: .whitespacesAndNewlines)
            guard let eq = trimmed.firstIndex(of: "=") else { continue }
            let key = String(trimmed[..<eq])
            let val = String(trimmed[trimmed.index(after: eq)...])
            if (key == "SAPISID" || key == "__Secure-3PAPISID") && !val.isEmpty {
                return true
            }
        }
        return false
    }

    private static func saveItem(_ value: String, account: String) {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmed.isEmpty {
            deleteItem(account: account)
            return
        }
        let data = Data(trimmed.utf8)
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
        SecItemDelete(query as CFDictionary)

        var attrs = query
        attrs[kSecValueData as String] = data
        attrs[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        SecItemAdd(attrs as CFDictionary, nil)
    }

    private static func readItem(account: String) -> String? {
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecReturnData as String: true,
            kSecMatchLimit as String: kSecMatchLimitOne,
        ]
        var result: AnyObject?
        let status = SecItemCopyMatching(query as CFDictionary, &result)
        guard status == errSecSuccess, let data = result as? Data else {
            return nil
        }
        return String(data: data, encoding: .utf8)
    }

    private static func deleteItem(account: String) {
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
        SecItemDelete(query as CFDictionary)
    }
}
