import Foundation

/* -demo serves fixtures; -screen <name> opens one sheet for captures */
struct LaunchOptions {
    let demo: Bool
    let screen: String?

    static let current = LaunchOptions(arguments: ProcessInfo.processInfo.arguments)

    init(arguments: [String]) {
        demo = arguments.contains("-demo")
        screen = arguments.firstIndex(of: "-screen").flatMap { index in
            arguments.indices.contains(index + 1) ? arguments[index + 1] : nil
        }
    }
}
