import UIKit

extension DeckViewController {
    func makeList() {
        var config = UICollectionLayoutListConfiguration(appearance: .plain)
        config.backgroundColor = .clear
        config.showsSeparators = false
        config.leadingSwipeActionsConfigurationProvider = { [weak self] path in self?.leadingSwipe(path) }
        config.trailingSwipeActionsConfigurationProvider = { [weak self] path in self?.trailingSwipe(path) }

        let layout = UICollectionViewCompositionalLayout.list(using: config)
        collectionView = UICollectionView(frame: .zero, collectionViewLayout: layout)
        collectionView.backgroundColor = .clear
        collectionView.delegate = self
        collectionView.translatesAutoresizingMaskIntoConstraints = false
        collectionView.refreshControl = refreshControl()
        view.insertSubview(collectionView, at: 0)

        NSLayoutConstraint.activate([
            collectionView.topAnchor.constraint(equalTo: view.topAnchor),
            collectionView.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            collectionView.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            collectionView.bottomAnchor.constraint(equalTo: view.bottomAnchor),
        ])
        dataSource = makeDataSource()
    }

    private func makeDataSource() -> UICollectionViewDiffableDataSource<String, DeckItem> {
        let card = UICollectionView.CellRegistration<DeckCardCell, String> { [weak self] cell, _, id in
            guard let self, let value = self.cards[id] else {
                return
            }

            let tint = self.model.servers.first { $0.id == value.serverId }.map { DeckDeviceTone.of($0.connection).color } ?? .r4(\.faint)

            cell.configure(value, shelved: self.shelved.contains(id), nowMs: ElapsedText.now(), open: id == self.openId, machineTint: tint)
        }
        let header = UICollectionView.CellRegistration<DeckSectionHeaderCell, DeckItem> { [weak self] cell, _, item in
            guard let self else {
                return
            }

            switch item {
            case .devicesHeader:
                cell.configure(title: "Devices", count: nil, chevron: nil) { self.actions.addServer() }
            case .header(let id):
                cell.configure(title: self.headers[id]?.title ?? "", count: self.headers[id]?.count ?? 0, chevron: nil)
            default:
                cell.configure(title: "Shelf", count: self.shelfCount, chevron: self.shelfOpen ? .chevronDown : .chevronRight)
            }
        }

        let devices = UICollectionView.CellRegistration<DeckDevicesCell, DeckItem> { [weak self] cell, _, _ in
            guard let self else {
                return
            }

            cell.configure(self.model.servers, selected: self.selectedServer, pick: { self.pick($0) }, add: { self.actions.addServer() })
        }
        let away = UICollectionView.CellRegistration<DeckAwayCell, DeckItem> { [weak self] cell, _, _ in
            guard let summary = self?.away else {
                return
            }

            cell.configure(summary) { self?.actions.catchUp() }
        }

        return UICollectionViewDiffableDataSource(collectionView: collectionView) { view, path, item in
            switch item {
            case .card(let id): view.dequeueConfiguredReusableCell(using: card, for: path, item: id)
            case .away: view.dequeueConfiguredReusableCell(using: away, for: path, item: item)
            case .devices: view.dequeueConfiguredReusableCell(using: devices, for: path, item: item)
            default: view.dequeueConfiguredReusableCell(using: header, for: path, item: item)
            }
        }
    }

    private func refreshControl() -> UIRefreshControl {
        let control = UIRefreshControl()

        control.addAction(UIAction { [weak self, weak control] _ in
            Task { @MainActor in
                let message = await self?.model.refresh()

                control?.endRefreshing()
                self?.toast(message)
            }
        }, for: .valueChanged)

        return control
    }

    func toast(_ message: String?) {
        guard let message else {
            return
        }

        ToastView.show(message, in: view)
    }

    func card(at path: IndexPath) -> InboxCard? {
        guard case .card(let id)? = dataSource.itemIdentifier(for: path) else {
            return nil
        }

        return cards[id]
    }
}
