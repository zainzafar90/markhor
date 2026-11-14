import Foundation

/* Caches: purged by system, not backed up */
final class ChatImageDisk: @unchecked Sendable {
    static let capBytes = 256 * 1024 * 1024
    static let shared = ChatImageDisk(
        root: FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0].appendingPathComponent("MarkhorImages", isDirectory: true),
        cap: capBytes
    )

    private let root: URL
    private let cap: Int
    private let files = FileManager.default
    private let queue = DispatchQueue(label: "markhor.images.disk", qos: .utility)
    private static let protection = FileAttributeKey.protectionKey

    init(root: URL, cap: Int) {
        self.root = root
        self.cap = cap
    }

    func data(_ key: ChatImageKey) -> Data? {
        guard let url = fileURL(key) else {
            return nil
        }

        do {
            return try Data(contentsOf: url)
        } catch {
            CoreLog.failed("image-disk-read", error)

            return nil
        }
    }

    /* a hit counts as use, so eviction keeps what is read */
    func fileURL(_ key: ChatImageKey) -> URL? {
        let url = location(key)

        guard files.fileExists(atPath: url.path) else {
            return nil
        }

        attempt("image-disk-touch") { try files.setAttributes([.modificationDate: Date()], ofItemAtPath: url.path) }

        return url
    }

    func store(_ data: Data, key: ChatImageKey) {
        attempt("image-disk-write") {
            try prepare(key)
            try data.write(to: location(key), options: [.atomic, .completeFileProtectionUntilFirstUserAuthentication])
        }
        trimLater()
    }

    /* moves a finished download in; the source is gone on success */
    func adopt(_ source: URL, key: ChatImageKey) -> URL? {
        let url = location(key)

        do {
            try prepare(key)

            if files.fileExists(atPath: url.path) {
                _ = try files.replaceItemAt(url, withItemAt: source)
            } else {
                try files.moveItem(at: source, to: url)
            }

            try files.setAttributes([Self.protection: FileProtectionType.completeUntilFirstUserAuthentication], ofItemAtPath: url.path)
        } catch {
            CoreLog.failed("image-disk-adopt", error)

            return nil
        }

        trimLater()

        return url
    }

    func removeEnvironment(_ environment: String) {
        let folder = root.appendingPathComponent(ChatImageKey.directory(of: environment), isDirectory: true)

        queue.sync {
            guard files.fileExists(atPath: folder.path) else {
                return
            }

            attempt("image-disk-remove") { try files.removeItem(at: folder) }
        }
    }

    /* least recently used files go until the total fits the cap */
    func trim() {
        queue.sync { evict() }
    }

    private func trimLater() {
        queue.async { [self] in evict() }
    }

    private func evict() {
        let keys: [URLResourceKey] = [.fileSizeKey, .contentModificationDateKey, .isRegularFileKey]

        guard let walker = files.enumerator(at: root, includingPropertiesForKeys: keys) else {
            return
        }

        var entries: [ChatImageEntry] = []

        for case let url as URL in walker {
            guard let values = try? url.resourceValues(forKeys: Set(keys)), values.isRegularFile == true else {
                continue
            }

            entries.append(ChatImageEntry(url: url, size: values.fileSize ?? 0, used: values.contentModificationDate ?? .distantPast))
        }

        for victim in ChatImageEviction.victims(entries, cap: cap) {
            attempt("image-disk-evict") { try files.removeItem(at: victim.url) }
        }
    }

    private func location(_ key: ChatImageKey) -> URL {
        root.appendingPathComponent(key.directory, isDirectory: true).appendingPathComponent(key.fileName)
    }

    private func prepare(_ key: ChatImageKey) throws {
        try files.createDirectory(
            at: root.appendingPathComponent(key.directory, isDirectory: true), withIntermediateDirectories: true,
            attributes: [Self.protection: FileProtectionType.completeUntilFirstUserAuthentication]
        )
    }

    private func attempt(_ name: String, _ work: () throws -> Void) {
        do {
            try work()
        } catch {
            CoreLog.failed(name, error)
        }
    }
}
