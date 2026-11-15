import XCTest
@testable import Markhor

final class ComposerLabelsTests: XCTestCase {
    func testTheLongSteerPromptIsShortened() {
        XCTAssertEqual(ComposerLabels.placeholder(reason: ComposerLabels.typePrompt), "Steer the agent")
    }

    func testOtherReasonsPassThrough() {
        XCTAssertEqual(ComposerLabels.placeholder(reason: "Offline: a steer is never queued."), "Offline: a steer is never queued.")
    }

    func testPillSplitsNameAndEffort() {
        XCTAssertEqual(ComposerLabels.pill(model: "Opus 5.5", effort: "high"), ComposerPillParts(name: "Opus 5.5", effort: "High"))
        XCTAssertEqual(ComposerLabels.pill(model: "Opus 5.5", effort: "high").title, "Opus 5.5 High")
    }

    func testPillDropsAPlaceholderEffort() {
        XCTAssertEqual(ComposerLabels.pill(model: "Opus", effort: "default"), ComposerPillParts(name: "Opus", effort: nil))
        XCTAssertEqual(ComposerLabels.modelTitle(model: "Opus", effort: " "), "Opus")
    }

    func testExtraHighReadsLikeTheWeb() {
        XCTAssertEqual(ComposerLabels.pill(model: "Opus 5.5", effort: "xhigh").effort, "Extra High")
    }

    func testUnknownAndDefaultNamesPassThrough() {
        XCTAssertEqual(ComposerLabels.modelTitle(model: "Default", effort: "default"), "Default")
        XCTAssertEqual(ComposerLabels.modelTitle(model: "Gpt Sol 6.1", effort: "low"), "Gpt Sol 6.1 Low")
    }

    @MainActor
    func testALongNameTruncatesBeforeTheEffort() {
        let chip = ComposerModelChip()
        let host = UIView(frame: CGRect(x: 0, y: 0, width: 150, height: 60))

        chip.translatesAutoresizingMaskIntoConstraints = false
        host.addSubview(chip)
        NSLayoutConstraint.activate([
            chip.leadingAnchor.constraint(equalTo: host.leadingAnchor),
            chip.trailingAnchor.constraint(equalTo: host.trailingAnchor),
        ])
        chip.show(ComposerPillParts(name: "Anthropic Claude Opus Extended Thinking 5.5", effort: "Extra High"), enabled: true)
        host.layoutIfNeeded()

        let wanted = chip.effortLabel.intrinsicContentSize.width

        XCTAssertGreaterThanOrEqual(chip.effortLabel.frame.width, wanted - 0.5)
        XCTAssertLessThan(chip.nameLabel.frame.width, chip.nameLabel.intrinsicContentSize.width)
    }
}
