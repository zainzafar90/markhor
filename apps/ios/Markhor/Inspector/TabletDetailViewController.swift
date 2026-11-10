import SwiftUI
import UIKit

/* chat plus a details pane when wide enough */
final class TabletDetailViewController: UIViewController {
    static let paneWidth: CGFloat = 300
    static let showFrom: CGFloat = 780

    private let row = UIStackView()
    private let pane: UIView

    init(chat: UIViewController, state: ChatInspectorState, model: AppModel) {
        let host = UIHostingController(rootView: ChatInspectorView(state: state, model: model))

        pane = host.view
        super.init(nibName: nil, bundle: nil)
        addChild(chat)
        addChild(host)
        row.addArrangedSubview(chat.view)
        row.addArrangedSubview(pane)
        chat.didMove(toParent: self)
        host.didMove(toParent: self)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    static func showsPane(width: CGFloat) -> Bool {
        width >= showFrom
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        row.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(row)
        pane.widthAnchor.constraint(equalToConstant: Self.paneWidth).isActive = true
        NSLayoutConstraint.activate([
            row.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            row.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            row.topAnchor.constraint(equalTo: view.topAnchor),
            row.bottomAnchor.constraint(equalTo: view.bottomAnchor),
        ])
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()

        let show = Self.showsPane(width: view.bounds.width)

        if pane.isHidden == show {
            pane.isHidden = !show
        }
    }
}
