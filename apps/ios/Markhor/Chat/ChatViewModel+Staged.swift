import UIKit

extension ChatViewModel {
    /* restored images load through the same path as sent ones */
    func loadStagedThumbnails() {
        for item in staged where item.isImage && item.thumbnail == nil {
            Task { @MainActor [weak self] in
                guard let self, let image = await thumbnail(item.id) else {
                    return
                }

                current.showThumbnail(image, for: item.id)
            }
        }
    }

    private func showThumbnail(_ image: UIImage, for id: String) {
        guard let at = staged.firstIndex(where: { $0.id == id }) else {
            return
        }

        let old = staged[at]

        staged[at] = StagedAttachment(id: old.id, name: old.name, isImage: old.isImage, thumbnail: image)
        refreshComposer()
    }
}
