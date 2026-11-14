import UIKit

/* fixed height, so connecting machines never shift the list */
final class DeckDevicesCell: UICollectionViewCell {
    static let height = GlassMetrics.pieceHeight + 8

    private let scroll = UIScrollView()
    private let row = UIStackView()

    override init(frame: CGRect) {
        super.init(frame: frame)
        scroll.showsHorizontalScrollIndicator = false
        scroll.alwaysBounceHorizontal = true
        row.spacing = 8
        row.translatesAutoresizingMaskIntoConstraints = false
        scroll.translatesAutoresizingMaskIntoConstraints = false
        scroll.addSubview(row)
        contentView.addSubview(scroll)

        let height = contentView.heightAnchor.constraint(equalToConstant: Self.height)

        height.priority = UILayoutPriority(999)
        NSLayoutConstraint.activate([
            height,
            scroll.topAnchor.constraint(equalTo: contentView.topAnchor),
            scroll.bottomAnchor.constraint(equalTo: contentView.bottomAnchor),
            scroll.leadingAnchor.constraint(equalTo: contentView.leadingAnchor),
            scroll.trailingAnchor.constraint(equalTo: contentView.trailingAnchor),
            row.topAnchor.constraint(equalTo: scroll.contentLayoutGuide.topAnchor, constant: 4),
            row.bottomAnchor.constraint(equalTo: scroll.contentLayoutGuide.bottomAnchor, constant: -4),
            row.leadingAnchor.constraint(equalTo: scroll.contentLayoutGuide.leadingAnchor, constant: 20),
            row.trailingAnchor.constraint(equalTo: scroll.contentLayoutGuide.trailingAnchor, constant: -20),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(_ servers: [ServerSummary], selected: String?, pick: @escaping (String?) -> Void, add: @escaping () -> Void) {
        row.arrangedSubviews.forEach { $0.removeFromSuperview() }

        guard !servers.isEmpty else {
            let chip = DeckDeviceChip(name: "Add a machine", icon: .plus, tone: nil, selected: false)

            chip.addAction(UIAction { _ in add() }, for: .touchUpInside)
            row.addArrangedSubview(chip)
            return
        }

        for server in servers {
            let kind = ServerMachineKind.of(name: server.name, host: server.host)
            let chip = DeckDeviceChip(name: server.name, icon: kind.icon, tone: .of(server.connection), selected: selected == server.id)

            chip.addAction(UIAction { _ in pick(selected == server.id ? nil : server.id) }, for: .touchUpInside)
            row.addArrangedSubview(chip)
        }
    }
}
