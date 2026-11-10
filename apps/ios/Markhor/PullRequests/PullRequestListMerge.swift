import Foundation

enum PullRequestListMerge {
    /* later page wins; first-seen order kept */
    static func rows(_ old: [PullRequestRow], _ next: [PullRequestRow]) -> [PullRequestRow] {
        var merged = old
        var place = Dictionary(old.enumerated().map { ($1.number, $0) }, uniquingKeysWith: { _, last in last })

        for row in next {
            if let at = place[row.number] {
                merged[at] = row
            } else {
                place[row.number] = merged.count
                merged.append(row)
            }
        }

        return merged
    }
}
