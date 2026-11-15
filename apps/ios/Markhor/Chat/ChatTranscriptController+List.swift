import UIKit

extension ChatTranscriptController {
    func makeList() {
        let size = NSCollectionLayoutSize(widthDimension: .fractionalWidth(1), heightDimension: .estimated(96))
        let item = NSCollectionLayoutItem(layoutSize: size)
        let group = NSCollectionLayoutGroup.vertical(layoutSize: size, subitems: [item])
        let layout = UICollectionViewCompositionalLayout(section: NSCollectionLayoutSection(group: group))

        let list = ChatCollectionView(frame: .zero, collectionViewLayout: layout)

        list.didLayout = { [weak self] in self?.pinTail() }
        collectionView = list
        collectionView.backgroundColor = .clear
        collectionView.delegate = self
        collectionView.keyboardDismissMode = .interactive
        collectionView.alwaysBounceVertical = true
        collectionView.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(collectionView)
        NSLayoutConstraint.activate([
            collectionView.topAnchor.constraint(equalTo: view.topAnchor),
            collectionView.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            collectionView.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            collectionView.trailingAnchor.constraint(equalTo: view.trailingAnchor),
        ])
        dataSource = makeDataSource()
    }

    private func makeDataSource() -> UICollectionViewDiffableDataSource<Int, String> {
        let user = UICollectionView.CellRegistration<ChatUserCell, String> { [weak self] cell, _, key in
            self.flatMap { vm in vm.viewModel.store.row(key).map { cell.configure($0, actions: vm.actions) } }
        }
        let assistant = UICollectionView.CellRegistration<ChatAssistantCell, String> { [weak self] cell, _, key in
            guard let self, let row = viewModel.store.row(key), case .assistant = row.body else {
                return
            }

            let shows = showsReplyActions(key)

            if shows { replyActionKeys.insert(key) } else { replyActionKeys.remove(key) }

            cell.configure(row, showsActions: shows, actions: actions)
        }
        let reasoning = UICollectionView.CellRegistration<ChatReasoningCell, String> { [weak self] cell, _, key in
            self.flatMap { vm in
                vm.viewModel.store.row(key).map { cell.configure($0, expanded: vm.expanded.contains(key), actions: vm.actions) }
            }
        }
        let tools = UICollectionView.CellRegistration<ChatToolGroupCell, String> { [weak self] cell, _, key in
            self.flatMap { vm in
                let open = ChatToolGroupRules.isOpen(key, in: vm.openGroups)

                vm.viewModel.store.row(key).map { cell.configure($0, expanded: open, actions: vm.actions) }
            }
        }
        let ask = UICollectionView.CellRegistration<ChatAskCell, String> { [weak self] cell, _, key in
            self.flatMap { vm in vm.viewModel.store.row(key).map { cell.configure($0, actions: vm.actions) } }
        }
        let marker = UICollectionView.CellRegistration<ChatMarkerCell, String> { [weak self] cell, _, key in
            self.flatMap { vm in vm.viewModel.store.row(key).map { cell.configure($0, actions: vm.actions) } }
        }

        let card = UICollectionView.CellRegistration<ChatFileCardCell, String> { [weak self] cell, _, key in
            guard let self, case .fileCard(let files, let caption)? = viewModel.store.row(key)?.body else {
                return
            }

            cell.configure(files: files, caption: caption, actions: actions)
        }

        let line = UICollectionView.CellRegistration<ChatStatusLineCell, String> { [weak self] cell, _, _ in
            self.flatMap { vm in
                let model = vm.viewModel

                cell.configure(
                    line: { model.waitClock.line(reduceMotion: UIAccessibility.isReduceMotionEnabled) },
                    running: Int(model.header.backgroundRunning), wakeup: model.header.wakeupAt, open: vm.actions.openTasks
                )
            }
        }

        return UICollectionViewDiffableDataSource(collectionView: collectionView) { [weak self] view, path, key in
            if key == ChatBackgroundRules.lineKey {
                return view.dequeueConfiguredReusableCell(using: line, for: path, item: key)
            }

            return switch self?.viewModel.store.row(key)?.body {
            case .user: view.dequeueConfiguredReusableCell(using: user, for: path, item: key)
            case .assistant: view.dequeueConfiguredReusableCell(using: assistant, for: path, item: key)
            case .reasoning: view.dequeueConfiguredReusableCell(using: reasoning, for: path, item: key)
            case .toolGroup: view.dequeueConfiguredReusableCell(using: tools, for: path, item: key)
            case .fileCard: view.dequeueConfiguredReusableCell(using: card, for: path, item: key)
            case .approval, .question: view.dequeueConfiguredReusableCell(using: ask, for: path, item: key)
            default: view.dequeueConfiguredReusableCell(using: marker, for: path, item: key)
            }
        }
    }

    func toggleReasoning(_ key: String) {
        if expanded.contains(key) {
            expanded.remove(key)
        } else {
            expanded.insert(key)
        }

        Haptics.tick()
        reconfigureInPlace(key)
    }

    func toggleToolGroup(_ key: String) {
        if openGroups.contains(key) {
            openGroups.remove(key)
        } else {
            openGroups.insert(key)
        }

        Haptics.tick()
        reconfigureInPlace(key)
    }
}
