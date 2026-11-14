import UIKit

/* every image entry point opens the same gallery */
extension ChatViewController {
    func openImage(_ file: AttachmentView) {
        openImage(id: file.attachmentId, name: file.name)
    }

    func openProjectImage(_ path: String, name: String) {
        openGallery(galleryProjectItem(path: path, name: name))
    }

    func openImage(id: String, name: String) {
        openGallery(galleryAttachmentItem(id: id, name: name))
    }

    private func openGallery(_ item: GalleryItem) {
        let store = transcript.viewModel.store
        let rows = store.keys.compactMap { store.row($0) }
        let items = galleryItems(rows: rows, loaded: viewModel.thumbnails.loadedKeys)
        let viewer = ChatGalleryViewController(
            opening: galleryOpening(items: items, open: item),
            loader: .make(model: viewModel)
        )

        SheetPresenter.top(of: self).present(viewer, animated: true)
    }
}
