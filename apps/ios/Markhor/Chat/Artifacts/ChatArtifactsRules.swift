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

        if entry.edited {
            parts.append("edited")
        }

        if let caption = entry.caption {
            parts.append(caption)
        }

        if gone {
            parts.append("not available")
        }

        return parts.joined(separator: ", ")
    }

    /* name, created or edited, then the counts */
    static func changedLabel(_ entry: ChangedEntry) -> String {
        var parts = [entry.name, entry.created ? "created" : "edited"]

        if !entry.created, let added = entry.additions {
            parts.append("\(added) added, \(entry.deletions ?? 0) removed")
        }

        return parts.joined(separator: ", ")
    }

    static func moreChanged(_ more: UInt32) -> String {
        "\(more) more changed \(more == 1 ? "file" : "files") in Changes"
    }

    static func kindWord(_ entry: ArtifactEntry) -> String {
        if entry.page {
            return "page"
        }

        return entry.kind == .image ? "image" : "file"
    }

    static func jumpHint(from: String?) -> String? {
        from.map { "From: \($0)" }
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
