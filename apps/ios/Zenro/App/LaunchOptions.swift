import Foundation

struct LaunchOptions {
    let demo: Bool
    let screen: String?
    let lab: Bool
    let bench: Bool
    let selftest: Bool

    static let current = LaunchOptions(arguments: ProcessInfo.processInfo.arguments)

    init(arguments: [String]) {
        demo = arguments.contains("-demo")
        lab = arguments.contains("-lab")
        bench = arguments.contains("-bench")
        selftest = arguments.contains("-selftest")
        screen = arguments.firstIndex(of: "-screen").flatMap { index in
            arguments.indices.contains(index + 1) ? arguments[index + 1] : nil
        }
    }
}
