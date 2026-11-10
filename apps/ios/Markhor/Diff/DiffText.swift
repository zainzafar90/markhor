import Foundation

/* wording for the read-only changes screen */
enum DiffText {
    static func fileName(_ path: String) -> String {
        path.split(separator: "/").last.map(String.init) ?? path
    }

    static func folder(_ path: String) -> String? {
        let parts = path.split(separator: "/")

        return parts.count > 1 ? parts.dropLast().joined(separator: "/") : nil
    }

    static func size(_ bytes: UInt64) -> String {
        ByteCountFormatter.string(fromByteCount: Int64(clamping: bytes), countStyle: .file)
    }

    /* nil when the patch is plain text to draw */
    static func note(_ patch: DiffPatchView) -> String? {
        switch patch {
        case .text(let lines): lines.isEmpty ? "No textual changes." : nil
        case .binary: "Binary file. No preview."
        case .tooLarge(let bytes): "Too large to show here (\(size(bytes))). Open it on your computer."
        }
    }

    static func summary(_ view: DiffView) -> String {
        let count = view.files.count
        let files = count == 1 ? "1 file" : "\(count) files"
        let base = "\(files) changed against \(view.baseBranch)"

        return view.truncated ? "\(base). Showing the first part." : base
    }

    static func stateWord(_ state: DiffFileState) -> String {
        switch state {
        case .added: "Added"
        case .modified: "Modified"
        case .deleted: "Deleted"
        case .renamed: "Renamed"
        }
    }

    static func tabsToSpaces(_ text: String) -> String {
        text.replacingOccurrences(of: "\t", with: "    ")
    }
}
