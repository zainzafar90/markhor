import UIKit

enum ClientFactory {
    static func make(_ options: LaunchOptions, listener: CoreListener) throws -> MarkhorFleet {
        if options.demo {
            return try MarkhorFleet.demo(listener: listener, servers: options.servers)
        }

        return try MarkhorFleet(config: config(), vaults: KeychainVaultFactory(), listener: listener)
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
