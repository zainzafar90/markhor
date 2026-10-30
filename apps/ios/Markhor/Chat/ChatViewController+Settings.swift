import UIKit

extension ChatViewController {
    func showSettings() {
        let draft = ChatSettingsDraft(settings: viewModel.settings, models: viewModel.models)
        let sheet = ChatSettingsSheet(
            draft: draft,
            load: { [core = viewModel.core, agent = viewModel.settings.agent] in try await core.models(agent) },
            save: { [weak self] change in
                guard let self else {
                    return nil
                }

                return await model.perform("apply-settings") { [core = viewModel.core] in _ = try await core.apply(change) }
            },
            close: { [weak self] in self?.dismissTop() }
        )

        SheetPresenter.present(sheet, from: self, detents: [.large()])
    }
}
