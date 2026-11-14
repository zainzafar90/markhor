import Foundation

/* text for Copy; formatting is dropped on purpose */
enum ChatPlainText {
    static func of(_ body: RowBody) -> String? {
        switch body {
        case .user(let text, _, _, _, _, _, _): text
        case .assistant(let blocks, _): blocks.map(block).joined(separator: "\n\n")
        case .reasoning(_, let text): text
        default: nil
        }
    }

    private static func block(_ block: RichBlock) -> String {
        switch block {
        case .paragraph(let spans), .heading(_, let spans): spans.map(\.text).joined()
        case .code(_, let text): text
        case .quote(let blocks): blocks.map(Self.block).joined(separator: "\n")
        case .list(_, _, let items): items.map { $0.blocks.map(Self.block).joined(separator: "\n") }.joined(separator: "\n")
        case .table(_, let header, let rows): ([header] + rows).map(row).joined(separator: "\n")
        case .rule: ""
        }
    }

    private static func row(_ cells: [TableCell]) -> String {
        cells.map { $0.spans.map(\.text).joined() }.joined(separator: "\t")
    }
}
