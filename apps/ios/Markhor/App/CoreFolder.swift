import Foundation
import os

/* outbox and drafts must outlive cache purges; never backed up */
enum CoreFolder {
    private static let log = Logger(subsystem: "local.markhor.mobile", category: "core-folder")
    private static let files = [
        "outbox.json", "outbox.unreadable.json", "drafts.json", "wipe-owed.json", "chat-blocks.json",
        "inbox-cache.json", "inbox-cache.left.json", "inbox-cache.window.json", "inbox-cache.alerts.json",
    ]

    static func path() throws -> String {
        let manager = FileManager.default
        let support = try manager.url(
            for: .applicationSupportDirectory, in: .userDomainMask, appropriateFor: nil, create: true
        )
        let caches = try manager.url(
            for: .cachesDirectory, in: .userDomainMask, appropriateFor: nil, create: true
        )
        var folder = support.appendingPathComponent("core", isDirectory: true)
        var keepOut = URLResourceValues()

        try manager.createDirectory(at: folder, withIntermediateDirectories: true)
        keepOut.isExcludedFromBackup = true
        try folder.setResourceValues(keepOut)
        adopt(files, from: caches, into: folder)

        return folder.path
    }

    /* the newer copy stays; a failed move retries next launch */
    static func adopt(_ names: [String], from old: URL, into folder: URL) {
        let manager = FileManager.default

        for name in names {
            let source = old.appendingPathComponent(name)
            let target = folder.appendingPathComponent(name)

            guard manager.fileExists(atPath: source.path) else {
                continue
            }

            do {
                if !manager.fileExists(atPath: target.path) {
                    try manager.moveItem(at: source, to: target)
                } else if modified(source) > modified(target) {
                    _ = try manager.replaceItemAt(target, withItemAt: source)
                } else {
                    try manager.removeItem(at: source)
                }
            } catch {
                log.error("core file not moved: \(name, privacy: .public)")
            }
        }
    }

    private static func modified(_ url: URL) -> Date {
        let values = try? url.resourceValues(forKeys: [.contentModificationDateKey])

        return values?.contentModificationDate ?? .distantPast
    }
}
