import UIKit

enum ClientFactory {
    static func make(_ options: LaunchOptions, listener: CoreListener) throws -> MarkhorClient {
        if options.demo {
            return try MarkhorClient.demo(listener: listener)
        }

        return try MarkhorClient(config: config(), vault: KeychainCredentialVault(), listener: listener)
    }

    private static func config() throws -> ClientConfig {
        let folder = try CoreFolder.path()
        let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "0"
        let device = UIDevice.current.userInterfaceIdiom == .pad ? "iPad" : "iPhone"
        let major = UIDevice.current.systemVersion.split(separator: ".").first.map(String.init) ?? "0"

        return ClientConfig(
            userAgent: "Markhor/\(version) (\(device); iOS \(major))",
            cacheDir: folder,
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
