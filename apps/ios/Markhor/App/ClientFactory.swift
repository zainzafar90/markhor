import UIKit

enum ClientFactory {
    static func make(_ options: LaunchOptions, listener: CoreListener) throws -> MarkhorClient {
        if options.demo {
            return try MarkhorClient.demo(listener: listener)
        }

        return try MarkhorClient(config: config(), vault: KeychainCredentialVault(), listener: listener)
    }

    private static func config() throws -> ClientConfig {
        let caches = try FileManager.default.url(
            for: .cachesDirectory, in: .userDomainMask, appropriateFor: nil, create: true
        )
        let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "0"
        let device = UIDevice.current.userInterfaceIdiom == .pad ? "iPad" : "iPhone"
        let major = UIDevice.current.systemVersion.split(separator: ".").first.map(String.init) ?? "0"

        return ClientConfig(
            userAgent: "Markhor/\(version) (\(device); iOS \(major))",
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
