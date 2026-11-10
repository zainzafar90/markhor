import SwiftUI
import UIKit

extension RootViewController {
    func dismissSheet() {
        SheetPresenter.top(of: self).dismiss(animated: true)
    }

    func review(_ card: InboxCard) {
        let model = self.model

        switch card.ask?.kind {
        case .approval:
            show(ApprovalSheet(
                viewModel: ApprovalViewModel(model: model, serverId: card.serverId, conversationId: card.id, approvalId: card.ask?.approvalId),
                model: model, close: { [weak self] in self?.dismissSheet() }
            ), detents: [.medium(), .large()])
        case .question:
            show(QuestionSheet(
                viewModel: QuestionViewModel(model: model, serverId: card.serverId, conversationId: card.id, questionId: card.ask?.questionId),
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
        show(SettingsSheet(
            model: model,
            close: { [weak self] in self?.dismissSheet() },
            addServer: { [weak self] in self?.showPair(locked: false) }
        ))
    }

    func showNewChat(fixture: String? = nil, prefill: NewChatPrefill? = nil) {
        let viewModel = NewChatViewModel(model: model)
        let anchor = SheetAnchor()

        viewModel.fixture = fixture
        viewModel.prefill = prefill

        viewModel.onCreated = { [weak self] serverId, id in
            anchor.completion { self?.openChat(serverId: serverId, id: $0) }(id)
        }
        show(NewChatSheet(viewModel: viewModel, close: anchor.cancel))
        anchor.sheet = SheetPresenter.top(of: self)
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

    func syncPair(connection: ConnectionState, link: String?) {
        guard launched, !model.claimingPair else {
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
