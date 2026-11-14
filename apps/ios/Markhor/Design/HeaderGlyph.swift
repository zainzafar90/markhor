import UIKit

/* one size and weight for every header glyph */
enum HeaderGlyph {
    static let hit = HeaderMetrics.hitHeight

    /* measured at 15pt: 11.3, 13.7, 13.7 tall */
    private static let scale: [String: CGFloat] = [
        "arrow.left": 1.1, "folder": 0.91, "arrow.triangle.branch": 0.91,
    ]

    static func factor(_ name: String) -> CGFloat {
        scale[name] ?? 1
    }

    static func image(_ name: String) -> UIImage? {
        let points = HeaderMetrics.glyphPoints * factor(name)
        let config = HeaderMetrics.configuration.applying(UIImage.SymbolConfiguration(pointSize: points))

        return UIImage(systemName: name, withConfiguration: config)
    }

    static func button(_ name: String, label: String, width: CGFloat = HeaderMetrics.hitWidth) -> UIButton {
        let button = UIButton(type: .system)

        button.setImage(image(name), for: .normal)
        button.tintColor = .r4(\.text)
        button.accessibilityLabel = label
        button.widthAnchor.constraint(equalToConstant: width).isActive = true
        button.heightAnchor.constraint(equalToConstant: HeaderMetrics.hitHeight).isActive = true

        return button
    }
}
