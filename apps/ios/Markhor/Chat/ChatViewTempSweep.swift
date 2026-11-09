import Foundation

enum ChatViewTempSweep {
    static let maxAge: TimeInterval = 60 * 60

    /* a kill mid-view leaves its copy behind */
    static func run(in directory: URL = FileManager.default.temporaryDirectory, now: Date = Date()) {
        let manager = FileManager.default

        do {
            let files = try manager.contentsOfDirectory(at: directory, includingPropertiesForKeys: [.contentModificationDateKey])

            for file in files where isStale(file, now: now) {
                try manager.removeItem(at: file)
            }
        } catch {
            CoreLog.failed("sweep-view-temporaries", error)
        }
    }

    static func isStale(_ file: URL, now: Date) -> Bool {
        guard file.lastPathComponent.hasPrefix("view-"),
              let modified = try? file.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate
        else {
            return false
        }

        return now.timeIntervalSince(modified) > maxAge
    }
}
