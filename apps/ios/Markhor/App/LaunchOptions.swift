import Foundation

struct LaunchOptions {
    let demo: Bool
    let screen: String?
    let lab: Bool
    let bench: Bool
    let selftest: Bool
    let solidChrome: Bool
    let servers: UInt32

    static let current = LaunchOptions(arguments: ProcessInfo.processInfo.arguments)

    init(arguments: [String]) {
        demo = arguments.contains("-demo")
        lab = arguments.contains("-lab")
        bench = arguments.contains("-bench")
        selftest = arguments.contains("-selftest")
        solidChrome = arguments.contains("-solid-chrome")
        screen = Self.value(of: "-screen", in: arguments)
        servers = Self.value(of: "-servers", in: arguments).flatMap(UInt32.init) ?? 1
    }

    private static func value(of flag: String, in arguments: [String]) -> String? {
        arguments.firstIndex(of: flag).flatMap { index in
            arguments.indices.contains(index + 1) ? arguments[index + 1] : nil
        }
    }
}
