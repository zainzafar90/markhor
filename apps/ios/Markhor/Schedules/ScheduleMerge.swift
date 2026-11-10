import Foundation

enum ScheduleMerge {
    static func rows(current: [ScheduleRow], incoming: [ScheduleRow]) -> [ScheduleRow] {
        let known = Dictionary(current.map { ($0.taskId, $0) }, uniquingKeysWith: { first, _ in first })

        return incoming.map { row in
            if let old = known[row.taskId], old.version > row.version {
                return old
            }

            return row
        }
    }
}
