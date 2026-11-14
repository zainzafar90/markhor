import UIKit

enum ChatHeaderMenu {
    static func build(_ items: [ChatHeaderMenuItem], files: @escaping () -> Void, changes: @escaping () -> Void) -> UIMenu {
        UIMenu(children: items.map { item in
            switch item {
            case .files:
                UIAction(title: "Files", image: LucideIcon.folder.image) { _ in files() }
            case .changes:
                UIAction(title: "Changes", image: LucideIcon.gitBranch.image) { _ in changes() }
            case .context(let percent):
                UIAction(title: ChatHeaderRules.contextTitle(percent: percent), image: LucideIcon.gauge.image, attributes: .disabled) { _ in }
            }
        })
    }
}
