import UIKit

extension DeckViewController {
    func layoutChrome() {
        empty.font = R4Font.ui(15, .regular)
        empty.textColor = .r4(\.faint)
        empty.textAlignment = .center
        empty.isHidden = true

        let scrim = GlassScrim()
        let guide = view.safeAreaLayoutGuide

        for subview in [scrim, banner, topBar, bottomBar] as [UIView] {
            subview.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(subview)
        }

        NSLayoutConstraint.activate([
            scrim.topAnchor.constraint(equalTo: view.topAnchor),
            scrim.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            scrim.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            scrim.bottomAnchor.constraint(equalTo: topBar.bottomAnchor, constant: GlassScrim.tail),
            topBar.topAnchor.constraint(equalTo: guide.topAnchor),
            topBar.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            topBar.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            banner.topAnchor.constraint(equalTo: topBar.bottomAnchor),
            banner.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            banner.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            bottomBar.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            bottomBar.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            bottomBar.bottomAnchor.constraint(equalTo: view.keyboardLayoutGuide.topAnchor, constant: -GlassMetrics.pieceGap),
        ])
    }

    func wireChrome() {
        topBar.usage.addAction(UIAction { [weak self] _ in self?.actions.usage() }, for: .touchUpInside)
        topBar.settings.addAction(UIAction { [weak self] _ in self?.actions.settings() }, for: .touchUpInside)
        bottomBar.newChat.addAction(UIAction { [weak self] _ in self?.actions.newChat() }, for: .touchUpInside)
        bottomBar.onQuery = { [weak self] in
            self?.query = $0
            self?.reapply()
        }
    }

    func pick(_ serverId: String?) {
        selectedServer = serverId
        Haptics.tick()
        reapply()
    }

    func reapply() {
        apply(model.snapshot, connection: model.connection, usage: model.usage)
    }

    /* rows clear the floating pieces at rest */
    func syncInsets() {
        let top = topBar.bounds.height + banner.bounds.height
        let bottom = max(view.bounds.height - bottomBar.frame.minY - view.safeAreaInsets.bottom, 0)

        if abs(collectionView.contentInset.top - top) > 0.5 {
            let atTop = collectionView.contentOffset.y <= -collectionView.adjustedContentInset.top + 1

            collectionView.contentInset.top = top

            if atTop {
                collectionView.contentOffset.y = -collectionView.adjustedContentInset.top
            }
        }

        if abs(collectionView.contentInset.bottom - bottom) > 0.5 {
            collectionView.contentInset.bottom = bottom
        }
    }
}
