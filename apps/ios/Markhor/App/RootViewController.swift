/* Derived from Zeron (MIT, © 2026 Wing) */
import Combine
import SwiftUI
import UIKit

/* two columns from 700 pt wide, otherwise the inbox-to-chat stack */
final class RootViewController: UISplitViewController {
    static let splitWidth: CGFloat = 700

    let model: AppModel
    var bag = Set<AnyCancellable>()
    weak var pairHost: UIViewController?
    var launched = false
    var pairLocked = false
    var openChatId: String? {
        didSet { [phoneDeck, tabletDeck].forEach { $0?.openId = openChatId } }
    }
    let phoneStack = UINavigationController()
    let listColumn = UINavigationController()
    let chatColumn = UINavigationController()
    var phoneDeck: DeckViewController?
    var tabletDeck: DeckViewController?
    var catchUp: CatchUpWalk?
    let catchUpBar = CatchUpBar()
    private var widthClass: UIUserInterfaceSizeClass = .unspecified

    init(model: AppModel) {
        self.model = model
        super.init(style: .doubleColumn)
        let actions = deckActions()
        let phone = DeckViewController(model: model, actions: actions)
        let tablet = DeckViewController(model: model, actions: actions)

        phoneDeck = phone
        tabletDeck = tablet
        [phoneStack, listColumn, chatColumn].forEach { $0.setNavigationBarHidden(true, animated: false) }
        phoneStack.viewControllers = [phone]
        listColumn.viewControllers = [tablet]
        chatColumn.viewControllers = [ChatPlaceholderViewController()]
        setViewController(listColumn, for: .primary)
        setViewController(chatColumn, for: .secondary)
        setViewController(phoneStack, for: .compact)
        preferredDisplayMode = .oneBesideSecondary
        preferredSplitBehavior = .displace
        preferredPrimaryColumnWidth = 400
        minimumPrimaryColumnWidth = 340
        maximumPrimaryColumnWidth = 460
        presentsWithGesture = false
        displayModeButtonVisibility = .never
        delegate = self
        phoneStack.delegate = self
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    /* the current chat or inbox, whichever layout shows it */
    var topViewController: UIViewController? {
        isCollapsed ? phoneStack.topViewController : chatColumn.topViewController
    }

    var deck: DeckViewController? {
        isCollapsed ? phoneDeck : tabletDeck
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.ground)
        model.onPairingChange = { [weak self] in self?.dropCatchUp() }
        phoneStack.interactivePopGestureRecognizer?.delegate = self
        Publishers.CombineLatest(model.$connection, model.$pairLink)
            .receive(on: RunLoop.main)
            .sink { [weak self] connection, link in self?.syncPair(connection: connection, link: link) }
            .store(in: &bag)
    }

    override func viewWillLayoutSubviews() {
        super.viewWillLayoutSubviews()

        let next: UIUserInterfaceSizeClass = view.bounds.width >= Self.splitWidth ? .regular : .compact

        if next != widthClass {
            widthClass = next
            traitOverrides.horizontalSizeClass = next
        }
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)

        guard !launched else {
            return
        }

        launched = true
        syncDecks()

        if model.options.selftest {
            ChatRowStoreSelfTest.run()
            AttentionSelfTest.run()
            NewChatSelfTest.run()
            LegacyDefaultsSelfTest.run()
        }

        syncPair(connection: model.connection, link: model.pairLink)
        Task { await ScreenFixtures.run(model.options.screen, root: self) }

        if model.options.lab {
            openChat(id: "lab-600")
        }
    }

    private func deckActions() -> DeckViewController.Actions {
        DeckViewController.Actions(
            review: { [weak self] in self?.review($0) },
            usage: { [weak self] in self?.showUsage() },
            settings: { [weak self] in self?.showSettings() },
            newChat: { [weak self] in self?.showNewChat() },
            chat: { [weak self] in self?.openChat(id: $0) },
            catchUp: { [weak self] in self?.startCatchUp() }
        )
    }
}

/* the nav bar is hidden, so swipe-back needs this */
extension RootViewController: UIGestureRecognizerDelegate {
    func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
        phoneStack.viewControllers.count > 1
    }
}
