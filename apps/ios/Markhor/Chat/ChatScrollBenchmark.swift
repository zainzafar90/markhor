import os
import UIKit

/* simulator proxy for S15: scrolls the whole chat and logs frame gaps */
@MainActor
final class ChatScrollBenchmark {
    private static let log = Logger(subsystem: "local.markhor.mobile", category: "bench")
    private let transcript: ChatTranscriptController
    private var link: CADisplayLink?
    private var last: CFTimeInterval = 0
    private var gaps: [Double] = []
    private let speed: CGFloat = 4000

    init(transcript: ChatTranscriptController) {
        self.transcript = transcript
    }

    func start() {
        transcript.following = false
        settle(remaining: 40)
    }

    /* walks to the top until every older page is loaded */
    private func settle(remaining: Int) {
        let list = transcript.collectionView!

        list.setContentOffset(CGPoint(x: 0, y: -list.adjustedContentInset.top), animated: false)

        guard transcript.viewModel.core.hasOlder(), remaining > 0 else {
            DispatchQueue.main.asyncAfter(deadline: .now() + 1) { [weak self] in self?.run() }
            return
        }

        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { [weak self] in self?.settle(remaining: remaining - 1) }
    }

    private func run() {
        let next = CADisplayLink(target: BenchTarget(self), selector: #selector(BenchTarget.tick(_:)))

        link = next
        last = 0
        gaps = []
        transcript.collectionView.contentOffset.y = -transcript.collectionView.adjustedContentInset.top
        next.add(to: .main, forMode: .common)
    }

    fileprivate func tick(_ stamp: CADisplayLink) {
        let list = transcript.collectionView!
        let limit = list.contentSize.height - list.bounds.height

        if last > 0 {
            gaps.append((stamp.timestamp - last) * 1000)
        }

        let step = speed * CGFloat(stamp.duration)

        last = stamp.timestamp
        list.contentOffset.y = min(list.contentOffset.y + step, limit)

        if list.contentOffset.y >= limit - 1 {
            finish()
        }
    }

    private func finish() {
        link?.invalidate()
        let sorted = gaps.sorted()

        guard !sorted.isEmpty else {
            return
        }

        let p50 = sorted[sorted.count / 2]
        let p95 = sorted[Int(Double(sorted.count) * 0.95)]
        let over = sorted.filter { $0 > 32 }.count
        let content = transcript.collectionView.contentSize.height

        Self.log.notice("bench frames=\(sorted.count) p50=\(p50, format: .fixed(precision: 1))ms p95=\(p95, format: .fixed(precision: 1))ms max=\(sorted.last ?? 0, format: .fixed(precision: 1))ms over32=\(over) content=\(content, format: .fixed(precision: 0))pt")
    }
}

private final class BenchTarget: NSObject {
    private weak var bench: ChatScrollBenchmark?

    init(_ bench: ChatScrollBenchmark) {
        self.bench = bench
    }

    @objc func tick(_ stamp: CADisplayLink) {
        MainActor.assumeIsolated { bench?.tick(stamp) }
    }
}
