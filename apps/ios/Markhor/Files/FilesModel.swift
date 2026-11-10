import Foundation

/* fetches only on open, tap and pull-to-refresh */
@MainActor
final class FilesModel: ObservableObject {
    enum Phase {
        case loading
        case failed(String)
        case folder(FolderView)
    }

    @Published private(set) var phase = Phase.loading
    @Published private(set) var file: Result<FileView, FilesFailure>?
    private let listFolder: (String) async throws -> FolderView
    private let readFile: (String) async throws -> FileView
    private var current = ""

    init(
        listFolder: @escaping (String) async throws -> FolderView,
        readFile: @escaping (String) async throws -> FileView
    ) {
        self.listFolder = listFolder
        self.readFile = readFile
    }

    func open(_ folder: String) async {
        current = folder

        do {
            phase = .folder(try await listFolder(folder))
        } catch is CancellationError {
            return
        } catch {
            phase = .failed(FilesFailure.text(error))
        }
    }

    func reload() async {
        await open(current)
    }

    func read(_ path: String) async {
        file = nil

        do {
            file = .success(try await readFile(path))
        } catch is CancellationError {
            return
        } catch {
            file = .failure(FilesFailure(message: FilesFailure.text(error)))
        }
    }
}

struct FilesFailure: Error {
    let message: String

    static func text(_ error: Error) -> String {
        guard let core = error as? CoreError else {
            NSLog("Files: load failed: %@", String(describing: type(of: error)))
            return "The files could not be loaded."
        }

        NSLog("Files: load failed: %@", core.logCode)

        return core.userMessage
    }
}
