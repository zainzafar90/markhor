/* Derived from Zeron (MIT, © 2026 Wing) */
import Combine
import SwiftUI
import UIKit

final class RootViewController: UINavigationController {
    let model: AppModel
    private var bag = Set<AnyCancellable>()
    private weak var pairHost: UIViewController?
    private var launched = false
    private var pairLocked = false

    init(model: AppModel) {
        self.model = model
        super.init(nibName: nil, bundle: nil)
        setNavigationBarHidden(true, animated: false)
        viewControllers = [DeckViewController(model: model, actions: actions())]
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.ground)
        interactivePopGestureRecognizer?.delegate = self
        Publishers.CombineLatest(model.$connection, model.$pairLink)
            .receive(on: RunLoop.main)
            .sink { [weak self] connection, link in self?.syncPair(connection: connection, link: link) }
            .store(in: &bag)
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)

        guard !launched else {
            return
        }

        launched = true

        if model.options.selftest {
            ChatRowStoreSelfTest.run()
        }

        syncPair(connection: model.connection, link: model.pairLink)
        Task { await ScreenFixtures.run(model.options.screen, root: self) }

        if model.options.lab {
            openChat(id: "lab-600")
        }
    }

    private func actions() -> DeckViewController.Actions {
        DeckViewController.Actions(
            review: { [weak self] in self?.review($0) },
            usage: { [weak self] in self?.showUsage() },
            settings: { [weak self] in self?.showSettings() },
            chat: { [weak self] in self?.openChat(id: $0) }
        )
    }

    func openChat(id: String) {
        if let open = topViewController as? ChatViewController, open.viewModel.conversationId == id {
            return
        }

        do {
            pushViewController(try ChatViewController(model: model, conversationId: id), animated: true)
        } catch {
            CoreLog.failed("open-chat", error)
            ToastView.show(userMessage(for: error), in: topViewController?.view ?? view)
        }
    }

    func dismissSheet() {
        SheetPresenter.top(of: self).dismiss(animated: true)
    }

    func review(_ card: InboxCard) {
        let model = self.model

        switch card.ask?.kind {
        case .approval:
            show(ApprovalSheet(
                viewModel: ApprovalViewModel(model: model, conversationId: card.id, approvalId: card.ask?.approvalId),
                model: model, close: { [weak self] in self?.dismissSheet() }
            ), detents: [.medium(), .large()])
        case .question:
            show(QuestionSheet(
                viewModel: QuestionViewModel(model: model, conversationId: card.id, questionId: card.ask?.questionId),
                close: { [weak self] in self?.dismissSheet() }
            ), detents: [.medium(), .large()])
        case nil:
            break
        }
    }

    func showUsage() {
        show(UsageSheet(model: model), detents: [.medium(), .large()])
    }

    func showSettings() {
        show(SettingsSheet(model: model, close: { [weak self] in self?.dismissSheet() }))
    }

    func show<Content: View>(_ content: Content, detents: [UISheetPresentationController.Detent] = [.large()]) {
        SheetPresenter.present(content, from: self, detents: detents)
    }

    func showPair(locked: Bool) {
        pairHost?.dismiss(animated: false)

        let model = self.model
        let link = model.pairLink
        let close: () -> Void = { [weak self] in self?.closePair() }
        let viewModel = PairViewModel(model: model, initialLink: link, onClaimed: close)

        model.consumePairLink()
        pairLocked = locked
        SheetPresenter.present(
            PairSheet(viewModel: viewModel, model: model, close: locked ? nil : close),
            from: self, fullScreen: true, locked: locked
        )
        pairHost = SheetPresenter.top(of: self)
    }

    private func closePair() {
        pairHost?.dismiss(animated: true)
        pairHost = nil
        pairLocked = false
    }

    private func syncPair(connection: ConnectionState, link: String?) {
        guard launched else {
            return
        }

        if connection == .unpaired {
            if pairHost == nil || link != nil {
                showPair(locked: true)
            }

            return
        }

        if link != nil {
            showPair(locked: false)
            return
        }

        if pairLocked {
            closePair()
        }
    }
}

/* the nav bar is hidden, so swipe-back needs this */
extension RootViewController: UIGestureRecognizerDelegate {
    func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
        viewControllers.count > 1
    }
}
