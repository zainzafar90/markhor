import UIKit

extension ChatViewController {
    func layoutChrome() {
        addChild(transcript)

        let scrim = UIVisualEffectView(effect: UIBlurEffect(style: .systemThinMaterial))
        let floor = UIView()

        floor.backgroundColor = .r4(\.ground)
        scrim.contentView.backgroundColor = UIColor.r4(\.ground).withAlphaComponent(0.72)
        statusScrim = scrim
        bottomFloor = floor

        for subview in [transcript.view!, floor, scrim, header, composer!] {
            subview.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(subview)
        }

        transcript.didMove(toParent: self)

        let guide = view.safeAreaLayoutGuide

        NSLayoutConstraint.activate([
            transcript.view.topAnchor.constraint(equalTo: view.topAnchor),
            transcript.view.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            transcript.view.leadingAnchor.constraint(equalTo: guide.leadingAnchor),
            transcript.view.trailingAnchor.constraint(equalTo: guide.trailingAnchor),
            scrim.topAnchor.constraint(equalTo: view.topAnchor),
            scrim.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            scrim.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            scrim.bottomAnchor.constraint(equalTo: guide.topAnchor),
            header.topAnchor.constraint(equalTo: guide.topAnchor),
            header.leadingAnchor.constraint(equalTo: guide.leadingAnchor),
            header.trailingAnchor.constraint(equalTo: guide.trailingAnchor),
            composer.leadingAnchor.constraint(equalTo: guide.leadingAnchor),
            composer.trailingAnchor.constraint(equalTo: guide.trailingAnchor),
            composer.bottomAnchor.constraint(equalTo: view.keyboardLayoutGuide.topAnchor),
            floor.topAnchor.constraint(equalTo: composer.bottomAnchor),
            floor.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            floor.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            floor.trailingAnchor.constraint(equalTo: view.trailingAnchor),
        ])
        transcript.setTopInset(GlassMetrics.headerHeight(for: traitCollection.preferredContentSizeCategory))
    }

    /* the list clears the card at its real height */
    func syncInsets() {
        transcript.setTopInset(header.bounds.height)
        transcript.setBottomDistance(view.bounds.height - composer.frame.minY)
    }
}
