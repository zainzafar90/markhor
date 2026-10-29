/* Derived from Zeron (MIT, © 2026 Wing) */
import Foundation

/* core calls arrive off the main thread; hop, then pull */
final class CoreListener: ClientListener, @unchecked Sendable {
    private let lock = NSLock()
    private weak var model: AppModel?

    func attach(_ model: AppModel) {
        lock.lock()
        defer { lock.unlock() }
        self.model = model
    }

    func onChange(scope: ChangeScope) {
        DispatchQueue.main.async { [weak self] in
            guard let model = self?.currentModel() else {
                return
            }

            MainActor.assumeIsolated { model.pull(scope) }
        }
    }

    private func currentModel() -> AppModel? {
        lock.lock()
        defer { lock.unlock() }
        return model
    }
}
