import UIKit

/* words and sizes for the artifacts chip and list */
enum ChatArtifactsRules {
    static let minHit: CGFloat = 44

    static func chipTitle(count: Int) -> String {
        "Artifacts · \(count)"
    }

    static func chipLabel(count: Int) -> String {
        "Artifacts, \(count) \(count == 1 ? "item" : "items")"
    }

    /* the caption, else the folder */
    static func detail(_ entry: ArtifactEntry) -> String? {
        if let caption = entry.caption {
            return caption
        }

        return entry.folder.isEmpty ? nil : entry.folder
    }

    /* name, kind, caption, then whether it is gone */
    static func rowLabel(_ entry: ArtifactEntry, gone: Bool) -> String {
        var parts = [entry.name, kindWord(entry)]

        if let caption = entry.caption {
            parts.append(caption)
        }

        if gone {
            parts.append("not available")
        }

        return parts.joined(separator: ", ")
    }

    static func kindWord(_ entry: ArtifactEntry) -> String {
        if entry.page {
            return "page"
        }

        return entry.kind == .image ? "image" : "file"
    }

    static func jumpHint(_ entry: ArtifactEntry) -> String? {
        entry.from.map { "From: \($0)" }
    }

    static func goneByRule(_ entry: ArtifactEntry) -> Bool {
        entry.kind == .image && entry.size > ChatFileCardRules.maxImageBytes
    }

    /* grows a short chip to the minimum touch height */
    static func hitFrame(_ frame: CGRect) -> CGRect {
        let extra = max(0, (minHit - frame.height) / 2)

        return frame.insetBy(dx: -8, dy: -extra)
    }
}
