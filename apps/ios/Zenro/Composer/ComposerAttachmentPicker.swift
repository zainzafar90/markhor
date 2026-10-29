/* Derived from Zeron (MIT, © 2026 Wing) */
import PhotosUI
import UIKit
import UniformTypeIdentifiers

/* photos and files; results arrive on main */
final class ComposerAttachmentPicker: NSObject, PHPickerViewControllerDelegate, UIDocumentPickerDelegate {
    var onPick: ([ComposerPickedItem]) -> Void = { _ in }
    var onProblem: (String) -> Void = { _ in }

    func present(from host: UIViewController) {
        let sheet = UIAlertController(title: nil, message: nil, preferredStyle: .actionSheet)

        sheet.addAction(UIAlertAction(title: "Photos", style: .default) { [weak self] _ in self?.photos(host) })
        sheet.addAction(UIAlertAction(title: "Files", style: .default) { [weak self] _ in self?.files(host) })
        sheet.addAction(UIAlertAction(title: "Cancel", style: .cancel))
        sheet.popoverPresentationController?.sourceView = host.view
        SheetPresenter.top(of: host).present(sheet, animated: true)
    }

    private func photos(_ host: UIViewController) {
        var config = PHPickerConfiguration()

        config.selectionLimit = 5
        config.filter = .images

        let picker = PHPickerViewController(configuration: config)

        picker.delegate = self
        SheetPresenter.top(of: host).present(picker, animated: true)
    }

    private func files(_ host: UIViewController) {
        let picker = UIDocumentPickerViewController(forOpeningContentTypes: [.item], asCopy: true)

        picker.allowsMultipleSelection = true
        picker.delegate = self
        SheetPresenter.top(of: host).present(picker, animated: true)
    }

    func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
        picker.dismiss(animated: true)
        Haptics.tick()

        for result in results {
            let provider = result.itemProvider
            let type = provider.registeredTypeIdentifiers.compactMap(UTType.init).first { $0.conforms(to: .image) }
            let name = (provider.suggestedName ?? "photo") + "." + (type?.preferredFilenameExtension ?? "jpg")

            provider.loadDataRepresentation(forTypeIdentifier: (type ?? .image).identifier) { [weak self] data, error in
                DispatchQueue.main.async { self?.finish(data, name: name, type: type, error: error) }
            }
        }
    }

    private func finish(_ data: Data?, name: String, type: UTType?, error: Error?) {
        guard let data else {
            onProblem(error == nil ? "That photo could not be read." : "That photo could not be loaded.")
            return
        }

        onPick([.bytes(data, name: name, mime: ComposerPickedItem.mime(for: type))])
    }

    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        Haptics.tick()
        onPick(urls.map { url in
            .file(url, name: url.lastPathComponent, mime: ComposerPickedItem.mime(for: UTType(filenameExtension: url.pathExtension)))
        })
    }
}
