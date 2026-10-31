import Foundation
import os

/* run with -selftest; logs one pass or fail line */
enum CoreFolderSelfTest {
    private static let log = Logger(subsystem: "local.markhor.mobile", category: "selftest")

    static func run() {
        let failures = checks().filter { !$0.passed }.map(\.name)

        if failures.isEmpty {
            log.notice("core folder selftest pass")
        } else {
            log.error("core folder selftest FAIL \(failures.joined(separator: ","), privacy: .public)")
        }
    }

    private static func checks() -> [(name: String, passed: Bool)] {
        [
            ("moves", moves()), ("keeps-newer", keepsNewer()), ("takes-newer", takesNewer()),
            ("excluded", excluded()),
        ]
    }

    private static func rig() throws -> (old: URL, folder: URL) {
        let base = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        let old = base.appendingPathComponent("old", isDirectory: true)
        let folder = base.appendingPathComponent("new", isDirectory: true)

        try FileManager.default.createDirectory(at: old, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)

        return (old, folder)
    }

    private static func write(_ text: String, _ url: URL, age: TimeInterval) throws {
        try text.write(to: url, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.modificationDate: Date(timeIntervalSinceNow: -age)], ofItemAtPath: url.path
        )
    }

    private static func outcome(oldAge: TimeInterval, newAge: TimeInterval?) throws -> (String, Bool) {
        let (old, folder) = try rig()
        let source = old.appendingPathComponent("a.json")
        let target = folder.appendingPathComponent("a.json")

        try write("old", source, age: oldAge)

        if let newAge {
            try write("new", target, age: newAge)
        }

        CoreFolder.adopt(["a.json"], from: old, into: folder)

        let kept = try String(contentsOf: target, encoding: .utf8)

        return (kept, FileManager.default.fileExists(atPath: source.path))
    }

    private static func moves() -> Bool {
        (try? outcome(oldAge: 10, newAge: nil)).map { $0 == ("old", false) } ?? false
    }

    private static func keepsNewer() -> Bool {
        (try? outcome(oldAge: 100, newAge: 10)).map { $0 == ("new", false) } ?? false
    }

    private static func takesNewer() -> Bool {
        (try? outcome(oldAge: 10, newAge: 100)).map { $0 == ("old", false) } ?? false
    }

    private static func excluded() -> Bool {
        guard let path = try? CoreFolder.path() else {
            return false
        }

        let values = try? URL(fileURLWithPath: path).resourceValues(forKeys: [.isExcludedFromBackupKey])

        return values?.isExcludedFromBackup == true
    }
}
