import UIKit

extension ChatViewController {
    func layoutChrome() {
        addChild(transcript)

        let scrim = GlassScrim()
        let floor = UIView()

        floor.backgroundColor = .r4(\.ground)
        let lift = GlassScrim(edge: .bottom)

        statusScrim = scrim
        bottomFloor = floor

        for subview in [transcript.view!, floor, scrim, lift, header, composer!] {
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
            scrim.bottomAnchor.constraint(equalTo: header.bottomAnchor, constant: GlassScrim.tail),
            header.topAnchor.constraint(equalTo: guide.topAnchor),
            header.leadingAnchor.constraint(equalTo: guide.leadingAnchor),
            header.trailingAnchor.constraint(equalTo: guide.trailingAnchor),
            composer.leadingAnchor.constraint(equalTo: guide.leadingAnchor),
            composer.trailingAnchor.constraint(equalTo: guide.trailingAnchor),
            composer.bottomAnchor.constraint(equalTo: view.keyboardLayoutGuide.topAnchor),
            lift.topAnchor.constraint(equalTo: composer.topAnchor, constant: -GlassScrim.tail),
            lift.bottomAnchor.constraint(equalTo: composer.bottomAnchor),
            lift.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            lift.trailingAnchor.constraint(equalTo: view.trailingAnchor),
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
