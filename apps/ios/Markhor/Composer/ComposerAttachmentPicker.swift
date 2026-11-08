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

            provider.loadFileRepresentation(forTypeIdentifier: (type ?? .image).identifier) { [weak self] url, error in
                let item = url.map { Self.shrunk($0, name: name, mime: ComposerPickedItem.mime(for: type)) }

                DispatchQueue.main.async { self?.finish(item, error: error) }
            }
        }
    }

    /* nil: too large to shrink under the limit */
    private static func shrunk(_ url: URL, name: String, mime: String) -> ComposerPickedItem? {
        let size = (try? url.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? 0

        guard ComposerImageShrink.readable(bytes: size), let data = try? Data(contentsOf: url) else {
            return nil
        }

        guard ComposerImageShrink.needs(mime: mime, bytes: data.count) else {
            return .bytes(data, name: name, mime: mime)
        }

        return ComposerImageShrink.shrink(data).map {
            .bytes($0, name: ComposerImageShrink.jpegName(name), mime: "image/jpeg")
        }
    }

    private func finish(_ item: ComposerPickedItem??, error: Error?) {
        guard let outcome = item else {
            onProblem(error == nil ? "That photo could not be read." : "That photo could not be loaded.")
            return
        }

        guard let item = outcome else {
            onProblem("That photo is too large to shrink.")
            return
        }

        onPick([item])
    }

    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        Haptics.tick()
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let picked = urls.map { Self.pickedFile($0) }

            DispatchQueue.main.async {
                self?.onPick(picked.compactMap { $0.item })
                picked.compactMap { $0.problem }.forEach { self?.onProblem($0) }
            }
        }
    }

    private static func pickedFile(_ url: URL) -> (item: ComposerPickedItem?, problem: String?) {
        let name = url.lastPathComponent
        let mime = ComposerPickedItem.mime(for: UTType(filenameExtension: url.pathExtension))
        let size = (try? url.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? 0

        guard ComposerImageShrink.needs(mime: mime, bytes: size) else {
            return (.file(url, name: name, mime: mime), nil)
        }

        guard ComposerImageShrink.readable(bytes: size),
              let data = try? Data(contentsOf: url), let small = ComposerImageShrink.shrink(data) else {
            return (nil, "\(name) is too large to shrink.")
        }

        return (.bytes(small, name: ComposerImageShrink.jpegName(name), mime: "image/jpeg"), nil)
    }
}
