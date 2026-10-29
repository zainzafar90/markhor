import UIKit

/* demo serves fixtures; live reads the Keychain vault */
enum ClientFactory {
    static func make(_ options: LaunchOptions, listener: CoreListener) throws -> ZenroClient {
        if options.demo {
            return try ZenroClient.demo(listener: listener)
        }

        return try ZenroClient(config: config(), vault: KeychainCredentialVault(), listener: listener)
    }

    private static func config() throws -> ClientConfig {
        let caches = try FileManager.default.url(
            for: .cachesDirectory, in: .userDomainMask, appropriateFor: nil, create: true
        )
        let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "0"
        let device = UIDevice.current.userInterfaceIdiom == .pad ? "iPad" : "iPhone"
        let major = UIDevice.current.systemVersion.split(separator: ".").first.map(String.init) ?? "0"

        return ClientConfig(
            userAgent: "Zenro/\(version) (\(device); iOS \(major))",
            cacheDir: caches.path,
            allowLoopbackHttp: isDebugBuild
        )
    }

    private static var isDebugBuild: Bool {
        #if DEBUG
        true
        #else
        false
        #endif
    }
}
