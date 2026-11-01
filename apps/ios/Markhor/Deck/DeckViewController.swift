/* Derived from Zeron (MIT, © 2026 Wing) */
import Combine
import UIKit

final class DeckViewController: UIViewController {
    struct Actions {
        var review: (InboxCard) -> Void
        var usage: () -> Void
        var settings: () -> Void
        var newChat: () -> Void
        var chat: (InboxCard) -> Void
        var catchUp: () -> Void
    }

    let model: AppModel
    let actions: Actions
    var collectionView: UICollectionView!
    var dataSource: UICollectionViewDiffableDataSource<String, DeckItem>!
    var cards: [String: InboxCard] = [:]
    var shelved: Set<String> = []
    var headers: [String: DeckSection] = [:]
    var shelfCount = 0
    var away: AwaySummary?
    var shelfOpen = false
    var isActive = true
    var openId: String? {
        didSet { reconfigureAll() }
    }
    private let topBar = DeckTopBar()
    private let banner = DeckBanner()
    private let empty = UILabel()
    private var bag = Set<AnyCancellable>()

    init(model: AppModel, actions: Actions) {
        self.model = model
        self.actions = actions
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.ground)
        layoutChrome()
        makeList()
        topBar.pill.addAction(UIAction { [weak self] _ in self?.actions.usage() }, for: .touchUpInside)
        topBar.newChat.addAction(UIAction { [weak self] _ in self?.actions.newChat() }, for: .touchUpInside)
        topBar.settings.addAction(UIAction { [weak self] _ in self?.actions.settings() }, for: .touchUpInside)
        bind()
        NotificationCenter.default.addObserver(
            self, selector: #selector(themeChanged), name: R4Theme.didChange, object: nil
        )
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        navigationController?.setNavigationBarHidden(true, animated: false)
        reconfigureAll()
    }

    @objc private func themeChanged() {
        reconfigureAll()
    }

    func reconfigureAll() {
        guard dataSource != nil else {
            return
        }

        var snapshot = dataSource.snapshot()
        snapshot.reconfigureItems(snapshot.itemIdentifiers)
        dataSource.apply(snapshot, animatingDifferences: false)
    }

    private func layoutChrome() {
        banner.isHidden = true
        empty.text = "Nothing needs you right now."
        empty.font = R4Font.ui(15, .regular)
        empty.textColor = .r4(\.faint)
        empty.textAlignment = .center
        empty.isHidden = true

        for subview in [topBar, banner] {
            subview.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(subview)
        }

        NSLayoutConstraint.activate([
            topBar.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor),
            topBar.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            topBar.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            banner.topAnchor.constraint(equalTo: topBar.bottomAnchor),
            banner.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            banner.trailingAnchor.constraint(equalTo: view.trailingAnchor),
        ])
    }

    private func bind() {
        Publishers.CombineLatest3(model.$snapshot, model.$connection, model.$usage)
            .receive(on: RunLoop.main)
            .sink { [weak self] snapshot, connection, usage in
                guard self?.isActive == true else {
                    return
                }

                self?.apply(snapshot, connection: connection, usage: usage)
            }
            .store(in: &bag)

        model.$lostServer
            .receive(on: RunLoop.main)
            .sink { [weak self] lost in
                guard let self, self.isActive else {
                    return
                }

                self.banner.show(DeckBanner.message(
                    for: self.model.snapshot, connection: self.model.connection, lostServer: lost
                ))
            }
            .store(in: &bag)
    }

    func apply(_ snapshot: InboxSnapshot, connection: ConnectionState, usage: UsageIsland?) {
        let previous = cards
        let sections = DeckSections.build(cards: snapshot.cards, shelf: snapshot.shelf, shelfOpen: shelfOpen, away: snapshot.away != nil)
        var next = NSDiffableDataSourceSnapshot<String, DeckItem>()

        cards = Dictionary((snapshot.cards + snapshot.shelf).map { ($0.key, $0) }, uniquingKeysWith: { _, last in last })
        shelved = Set(snapshot.shelf.map(\.key))
        shelfCount = snapshot.shelf.count
        away = snapshot.away
        headers = Dictionary(uniqueKeysWithValues: sections.map { ($0.id, $0) })

        for section in sections {
            next.appendSections([section.id])
            next.appendItems(section.items, toSection: section.id)
        }

        let known = Set(next.itemIdentifiers).intersection(dataSource.snapshot().itemIdentifiers)
        next.reconfigureItems(known.filter { needsRefresh($0, previous: previous) })
        dataSource.apply(next, animatingDifferences: view.window != nil)
        chrome(snapshot, connection: connection, usage: usage)
    }

    private func needsRefresh(_ item: DeckItem, previous: [String: InboxCard]) -> Bool {
        switch item {
        case .card(let id): previous[id] != cards[id]
        case .header, .shelfToggle, .away: true
        }
    }

    private func chrome(_ snapshot: InboxSnapshot, connection: ConnectionState, usage: UsageIsland?) {
        topBar.show(connection: connection, usage: usage)
        banner.show(DeckBanner.message(for: snapshot, connection: connection, lostServer: model.lostServer))
        empty.isHidden = !(snapshot.cards.isEmpty && (snapshot.shelf.isEmpty || !shelfOpen) && connection == .connected)
        collectionView.backgroundView = empty
    }
}
