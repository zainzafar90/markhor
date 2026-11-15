import XCTest
@testable import Markhor

@MainActor
final class ComposerClosingLayoutTests: XCTestCase {
    /* bar sits on the bottom edge */
    private func fieldGap(closing: ClosingBox?) -> CGFloat {
        let bar = ComposerBar(actions: ComposerLayoutFixture.actions)
        let host = UIView(frame: CGRect(x: 0, y: 0, width: 320, height: 640))

        bar.translatesAutoresizingMaskIntoConstraints = false
        host.addSubview(bar)
        NSLayoutConstraint.activate([
            bar.leadingAnchor.constraint(equalTo: host.leadingAnchor),
            bar.trailingAnchor.constraint(equalTo: host.trailingAnchor),
            bar.bottomAnchor.constraint(equalTo: host.bottomAnchor),
        ])
        bar.show(ComposerLayoutFixture.state(closing: closing), staged: [], settings: ComposerLayoutFixture.settings, text: "", quickAllowed: false, notice: nil, cacheNotice: nil)
        host.layoutIfNeeded()

        let frame = bar.convert(bar.field.bounds, from: bar.field)

        return host.bounds.maxY - bar.frame.minY - frame.maxY
    }

    func testTheClosingBoxNeverMovesTheTextField() {
        let box = ClosingBox(blockId: "b", recap: "Done", question: "Ship it?", replies: [
            ClosingReply(text: "Yes", commandId: "1"), ClosingReply(text: "Not yet", commandId: "2"),
        ])

        XCTAssertEqual(fieldGap(closing: nil), fieldGap(closing: box), accuracy: 0.01)
    }
}
