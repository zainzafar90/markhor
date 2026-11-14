import UIKit

struct ChatImageGridCell: Equatable {
    let index: Int
    let frame: CGRect
    /* images beyond those shown */
    let hidden: Int
    /* outline corners; the rest are inner */
    let corners: UIRectCorner
}

struct ChatImageGridPlan: Equatable {
    static let empty = ChatImageGridPlan(size: .zero, cells: [])

    let size: CGSize
    let cells: [ChatImageGridCell]
}

/* points; plan ignores loaded pictures */
enum ChatImageGridLayout {
    static let gap: CGFloat = 4
    static let singleSide: CGFloat = 220
    static let widest: CGFloat = 300
    static let maxShown = 6
    static let defaultAspect: CGFloat = 4.0 / 3.0
    static let aspectRange: ClosedRange<CGFloat> = (3.0 / 4.0)...(16.0 / 9.0)

    static func plan(count: Int, width: CGFloat, aspect: CGFloat? = nil) -> ChatImageGridPlan {
        guard count > 0, width > 0 else {
            return .empty
        }

        return count == 1 ? single(width: width, aspect: aspect) : tiles(count: count, width: width)
    }

    static func shown(_ count: Int) -> Int {
        min(count, maxShown)
    }

    static func columns(_ count: Int) -> Int {
        switch count {
        case 1: 1
        case 2, 4: 2
        default: 3
        }
    }

    static func clamped(_ aspect: CGFloat?) -> CGFloat {
        min(max(aspect ?? defaultAspect, aspectRange.lowerBound), aspectRange.upperBound)
    }

    private static func single(width: CGFloat, aspect: CGFloat?) -> ChatImageGridPlan {
        let ratio = clamped(aspect)
        let longest = min(singleSide, width)
        let size = ratio >= 1 ? CGSize(width: longest, height: longest / ratio) : CGSize(width: longest * ratio, height: longest)
        let cell = ChatImageGridCell(index: 0, frame: CGRect(origin: .zero, size: size), hidden: 0, corners: .allCorners)

        return ChatImageGridPlan(size: size, cells: [cell])
    }

    private static func tiles(count: Int, width: CGFloat) -> ChatImageGridPlan {
        let cols = columns(count)
        let shown = shown(count)
        let rows = (shown + cols - 1) / cols
        let total = min(width, widest)
        let side = (total - gap * CGFloat(cols - 1)) / CGFloat(cols)
        let cells = (0..<shown).map { index -> ChatImageGridCell in
            let row = index / cols
            let col = index % cols
            let origin = CGPoint(x: CGFloat(col) * (side + gap), y: CGFloat(row) * (side + gap))

            return ChatImageGridCell(
                index: index, frame: CGRect(origin: origin, size: CGSize(width: side, height: side)),
                hidden: index == maxShown - 1 ? max(count - maxShown, 0) : 0,
                corners: outline(row: row, col: col, cols: cols, shown: shown)
            )
        }
        let height = CGFloat(rows) * side + CGFloat(rows - 1) * gap

        return ChatImageGridPlan(size: CGSize(width: total, height: height), cells: cells)
    }

    /* outline corner: no touching neighbour */
    private static func outline(row: Int, col: Int, cols: Int, shown: Int) -> UIRectCorner {
        func has(_ r: Int, _ c: Int) -> Bool {
            r >= 0 && c >= 0 && c < cols && r * cols + c < shown
        }

        var corners: UIRectCorner = []

        if !has(row - 1, col), !has(row, col - 1) {
            corners.insert(.topLeft)
        }

        if !has(row - 1, col), !has(row, col + 1) {
            corners.insert(.topRight)
        }

        if !has(row + 1, col), !has(row, col - 1) {
            corners.insert(.bottomLeft)
        }

        if !has(row + 1, col), !has(row, col + 1) {
            corners.insert(.bottomRight)
        }

        return corners
    }
}
