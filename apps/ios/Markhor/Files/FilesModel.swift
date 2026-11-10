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
    @Published private(set) var shown: [AttributedString] = []
    @Published private(set) var fileProblem: String?
    private let listFolder: (String) async throws -> FolderView
    private let readFile: (String) async throws -> FileView
    private var current = ""
    private var folderGeneration = 0
    private var fileGeneration = 0

    init(
        listFolder: @escaping (String) async throws -> FolderView,
        readFile: @escaping (String) async throws -> FileView
    ) {
        self.listFolder = listFolder
        self.readFile = readFile
    }

    func open(_ folder: String) async {
        current = folder
        folderGeneration += 1

        let mine = folderGeneration

        do {
            let view = try await listFolder(folder)

            guard mine == folderGeneration else {
                return
            }

            phase = .folder(view)
        } catch is CancellationError {
            return
        } catch {
            guard mine == folderGeneration else {
                return
            }

            phase = .failed(FilesFailure.text(error))
        }
    }

    func reload() async {
        await open(current)
    }

    func read(_ path: String) async {
        file = nil
        shown = []
        fileProblem = nil
        await load(path)
    }

    /* keeps the shown file while refreshing */
    func reloadFile(_ path: String) async {
        await load(path)
    }

    private func load(_ path: String) async {
        fileGeneration += 1

        let mine = fileGeneration

        do {
            let view = try await readFile(path)

            guard mine == fileGeneration else {
                return
            }

            shown = FileColour.lines(view.body, path: path)
            file = .success(view)
            fileProblem = nil
        } catch is CancellationError {
            return
        } catch {
            guard mine == fileGeneration else {
                return
            }

            let message = FilesFailure.text(error)

            if case .success = file {
                fileProblem = message
            } else {
                file = .failure(FilesFailure(message: message))
            }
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
