import UIKit

/* one size and weight for every header glyph */
enum HeaderGlyph {
    static let pointSize: CGFloat = 18
    static let weight = UIImage.SymbolWeight.regular
    static let hit: CGFloat = 44

    static func image(_ name: String) -> UIImage? {
        UIImage(systemName: name, withConfiguration: UIImage.SymbolConfiguration(pointSize: pointSize, weight: weight))
    }

    static func button(_ name: String, label: String) -> UIButton {
        let button = UIButton(type: .system)

        button.setImage(image(name), for: .normal)
        button.tintColor = .r4(\.text)
        button.accessibilityLabel = label
        button.widthAnchor.constraint(equalToConstant: hit).isActive = true
        button.heightAnchor.constraint(equalToConstant: hit).isActive = true

        return button
    }
}
