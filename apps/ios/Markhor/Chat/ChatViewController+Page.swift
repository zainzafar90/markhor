import UIKit

extension ChatViewController {
    func playPage(path: String) {
        let chat = viewModel.conversationId
        let serverId = viewModel.serverId
        let ticket = model.ticket(for: serverId)
        let model = model
        let loader = PageLoader(
            open: { try await model.client(for: serverId).openPage(conversationId: chat, path: path, ticket: ticket) },
            renew: { try await model.client(for: serverId).renewPage(linkId: $0, ticket: ticket) }
        )
        let page = PageViewController(
            path: path,
            memoryKey: PageCardMemory.key(chat: chat, path: path),
            loader: loader,
            demoHTML: LaunchOptions.current.demo ? PageDemoSample.html : nil
        )

        page.baseline = pageSignal(path: path)
        pagePlayer = page
        SheetPresenter.top(of: self).present(page, animated: true)
    }

    func refreshPage() {
        guard let page = pagePlayer else {
            return
        }

        page.contentMayHaveChanged(pageSignal(path: page.path))
    }

    private func pageSignal(path: String) -> PageReloadSignal {
        let store = viewModel.store

        return PagePlayerRules.signal(rows: store.keys.compactMap { store.row($0) }, path: path)
    }
}
