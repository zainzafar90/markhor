import UIKit

/* follows the tail until reader scrolls up */
final class ChatTranscriptController: UIViewController {
    let viewModel: ChatViewModel
    let actions: ChatRowActions
    var collectionView: UICollectionView!
    var dataSource: UICollectionViewDiffableDataSource<Int, String>!
    var expanded = Set<String>()
    var openGroups = Set<String>()
    var following = true
    let jump = ChatJumpButton()
    var jumpBottom: NSLayoutConstraint?
    var bottomDistance: CGFloat = 0
    var replyActionKeys = Set<String>()

    init(viewModel: ChatViewModel, actions: ChatRowActions) {
        self.viewModel = viewModel
        self.actions = actions
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .clear
        makeList()
        makeJump()
        NotificationCenter.default.addObserver(
            self, selector: #selector(restyle), name: ChatTextSize.didChange, object: nil
        )
        NotificationCenter.default.addObserver(
            self, selector: #selector(restyle), name: ChatCodeFont.didChange, object: nil
        )
        NotificationCenter.default.addObserver(
            self, selector: #selector(refilter), name: ChatToolDisplay.didChange, object: nil
        )
    }

    @objc private func restyle() {
        var snapshot = dataSource.snapshot()

        snapshot.reconfigureItems(snapshot.itemIdentifiers)
        dataSource.apply(snapshot, animatingDifferences: false)
    }

    @objc private func refilter() {
        var snapshot = dataSource.snapshot()

        sync(&snapshot, to: visibleKeys)
        dataSource.apply(snapshot, animatingDifferences: false)
    }

    private var visibleKeys: [String] {
        let rows = ChatToolDisplay.current.visible(viewModel.store.keys, row: viewModel.store.row)

        let shown = viewModel.header.backgroundRunning > 0 || viewModel.header.wakeupAt != nil || viewModel.waitClock.state != .none

        return shown ? rows + [ChatBackgroundRules.lineKey] : rows
    }

    /* the line comes and goes under the last message */
    func refreshBackgroundLine() {
        patch(prepended: false, updated: [ChatBackgroundRules.lineKey])
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()

        if following, !collectionView.isDragging, !collectionView.isDecelerating {
            scrollToBottom()
        }
    }

    func apply(_ change: ChatRowChange) {
        switch change {
        case .reset: reload()
        case .delta(let prepended, let updated): patch(prepended: prepended, updated: updated)
        }
    }

    func reload() {
        var snapshot = NSDiffableDataSourceSnapshot<Int, String>()

        snapshot.appendSections([0])
        snapshot.appendItems(visibleKeys, toSection: 0)
        dataSource.apply(snapshot, animatingDifferences: false)
        scrollToBottom()
    }

    func patch(prepended: Bool, updated: [String]) {
        let keys = visibleKeys
        var snapshot = dataSource.snapshot()

        guard snapshot.numberOfSections > 0 else {
            reload()
            return
        }

        let rowsOf = { (keys: [String]) in keys.last { $0 != ChatBackgroundRules.lineKey } }
        let grewAtTail = rowsOf(snapshot.itemIdentifiers) != rowsOf(keys)
        let anchor = prepended ? captureAnchor() : nil

        sync(&snapshot, to: keys)

        let present = Set(snapshot.itemIdentifiers)

        snapshot.reconfigureItems(updated.filter(present.contains))
        dataSource.apply(snapshot, animatingDifferences: false)

        if let anchor {
            restore(anchor)
        } else if following {
            scrollToBottom()
        } else if grewAtTail {
            refreshJump()
        }
    }

    /* inserts walk final order; removals first */
    private func sync(_ snapshot: inout NSDiffableDataSourceSnapshot<Int, String>, to keys: [String]) {
        let wanted = Set(keys)
        let have = Set(snapshot.itemIdentifiers)

        snapshot.deleteItems(snapshot.itemIdentifiers.filter { !wanted.contains($0) })

        for (index, key) in keys.enumerated() where !have.contains(key) {
            if index == 0, let first = snapshot.itemIdentifiers.first {
                snapshot.insertItems([key], beforeItem: first)
            } else if index > 0, snapshot.itemIdentifiers.contains(keys[index - 1]) {
                snapshot.insertItems([key], afterItem: keys[index - 1])
            } else {
                snapshot.appendItems([key])
            }
        }
    }

    func reconfigureAsks() {
        var snapshot = dataSource.snapshot()
        let asks = snapshot.itemIdentifiers.filter { key in
            switch viewModel.store.row(key)?.body {
            case .approval?, .question?: true
            default: false
            }
        }

        snapshot.reconfigureItems(asks)
        dataSource.apply(snapshot, animatingDifferences: false)
    }

    func reconfigure(_ key: String) {
        var snapshot = dataSource.snapshot()

        snapshot.reconfigureItems([key])
        dataSource.apply(snapshot, animatingDifferences: false)
    }

    func pinTail() {
        guard following, !collectionView.isDragging, !collectionView.isDecelerating else {
            return
        }

        let target = bottomOffset()

        if abs(collectionView.contentOffset.y - target) > 0.5 {
            collectionView.contentOffset.y = target
        }
    }

    func bottomOffset() -> CGFloat {
        let bottom = collectionView.contentSize.height + collectionView.adjustedContentInset.bottom - collectionView.bounds.height

        return max(bottom, -collectionView.adjustedContentInset.top)
    }

    func scrollToBottom() {
        collectionView.layoutIfNeeded()

        let target = bottomOffset()

        if abs(collectionView.contentOffset.y - target) > 0.5 {
            collectionView.contentOffset.y = target
        }

        setJump(visible: false)
    }
}
