import UIKit

extension ChatViewController {
    func openImage(_ file: AttachmentView) {
        openImage(id: file.attachmentId, name: file.name)
    }

    func openProjectImage(_ path: String, name: String) {
        let model = viewModel
        let viewer = ChatImageViewController(name: name) { try await model.fullProjectImage(path) }

        SheetPresenter.top(of: self).present(viewer, animated: true)
    }

    func openImage(id: String, name: String) {
        let model = viewModel
        let viewer = ChatImageViewController(name: name) { try await model.fullImage(id) }

        SheetPresenter.top(of: self).present(viewer, animated: true)
    }
}
