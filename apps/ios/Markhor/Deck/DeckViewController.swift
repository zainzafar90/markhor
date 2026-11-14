/* Derived from Zeron (MIT, © 2026 Wing) */
import Combine
import UIKit

final class DeckViewController: UIViewController {
    struct Actions {
        var review: (InboxCard) -> Void
        var usage: () -> Void
        var settings: () -> Void
        var addServer: () -> Void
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
    let topBar = DeckTopBar()
    let bottomBar = DeckBottomBar()
    let banner = DeckBanner()
    let empty = UILabel()
    var selectedServer: String?
    var query = ""
    var shownConnections: [String: ConnectionState] = [:]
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
        wireChrome()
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

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        syncInsets()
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

        model.$servers
            .receive(on: RunLoop.main)
            .sink { [weak self] _ in self?.reapply() }
            .store(in: &bag)

        model.$notice
            .receive(on: RunLoop.main)
            .sink { [weak self] notice in
                guard let self, self.isActive else {
                    return
                }

                self.banner.show(DeckBanner.message(
                    for: self.model.snapshot, connection: self.model.connection, notice: notice
                ))
            }
            .store(in: &bag)
    }

    func apply(_ snapshot: InboxSnapshot, connection: ConnectionState, usage: UsageIsland?) {
        let previous = cards
        let narrowed = selectedServer != nil || !query.isEmpty

        if let chosen = selectedServer, !model.servers.contains(where: { $0.id == chosen }) {
            selectedServer = nil
        }

        let live = DeckFilter.visible(snapshot.cards, serverId: selectedServer, query: query)
        let shelf = DeckFilter.visible(snapshot.shelf, serverId: selectedServer, query: query)
        let sections = DeckSections.build(cards: live, shelf: shelf, shelfOpen: shelfOpen, away: snapshot.away != nil && !narrowed)
        var next = NSDiffableDataSourceSnapshot<String, DeckItem>()

        next.appendSections(["devices"])
        next.appendItems([.devicesHeader, .devices], toSection: "devices")

        cards = Dictionary((snapshot.cards + snapshot.shelf).map { ($0.key, $0) }, uniquingKeysWith: { _, last in last })
        shelved = Set(shelf.map(\.key))
        shelfCount = shelf.count
        away = narrowed ? nil : snapshot.away
        headers = Dictionary(uniqueKeysWithValues: sections.map { ($0.id, $0) })

        for section in sections {
            next.appendSections([section.id])
            next.appendItems(section.items, toSection: section.id)
        }

        let connections = Dictionary(model.servers.map { ($0.id, $0.connection) }, uniquingKeysWith: { _, last in last })
        let tintChanged = connections != shownConnections
        let known = Set(next.itemIdentifiers).intersection(dataSource.snapshot().itemIdentifiers)

        shownConnections = connections
        next.reconfigureItems(known.filter { tintChanged || needsRefresh($0, previous: previous) })
        dataSource.apply(next, animatingDifferences: view.window != nil)
        chrome(snapshot, shown: live, connection: connection, usage: usage)
    }

    private func needsRefresh(_ item: DeckItem, previous: [String: InboxCard]) -> Bool {
        switch item {
        case .card(let id): previous[id] != cards[id]
        case .header, .shelfToggle, .away, .devicesHeader, .devices: true
        }
    }

    private func chrome(_ snapshot: InboxSnapshot, shown: [InboxCard], connection: ConnectionState, usage: UsageIsland?) {
        let narrowed = selectedServer != nil || !query.isEmpty

        topBar.show(connection: connection, usage: usage)
        topBar.show(machines: model.servers, selected: selectedServer) { [weak self] in self?.pick($0) }
        banner.show(DeckBanner.message(for: snapshot, connection: connection, notice: model.notice))
        empty.text = narrowed ? "No chats match." : "Nothing needs you right now."
        empty.isHidden = !(shown.isEmpty && (snapshot.shelf.isEmpty || !shelfOpen || narrowed) && connection == .connected)
        collectionView.backgroundView = empty
    }
}
