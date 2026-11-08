import SwiftUI
import UIKit

enum ProjectInitial {
    /* same fallback as Android */
    static func of(_ name: String?) -> String {
        guard let first = name?.trimmingCharacters(in: .whitespacesAndNewlines).first else {
            return "\u{00B7}"
        }

        return String(first).uppercased()
    }
}

/* lettered square in the project colour */
final class DeckProjectMark: UIView {
    private let letter = UILabel()

    override init(frame: CGRect) {
        super.init(frame: frame)
        layer.cornerRadius = 4
        letter.font = R4Font.ui(11, .medium, style: .caption1)
        letter.textColor = UIColor(hex: R4.night.ground)
        letter.translatesAutoresizingMaskIntoConstraints = false
        addSubview(letter)
        isAccessibilityElement = false

        NSLayoutConstraint.activate([
            widthAnchor.constraint(equalToConstant: 16),
            heightAnchor.constraint(equalToConstant: 16),
            letter.centerXAnchor.constraint(equalTo: centerXAnchor),
            letter.centerYAnchor.constraint(equalTo: centerYAnchor),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(projectId: String?, name: String?) {
        backgroundColor = DeckProjectColor.color(for: projectId)
        letter.text = ProjectInitial.of(name)
    }
}

struct ProjectMarkView: View {
    let projectId: String?
    let name: String?

    var body: some View {
        Text(ProjectInitial.of(name))
            .font(.r4(11, .medium))
            .foregroundStyle(Color(uiColor: UIColor(hex: R4.night.ground)))
            .frame(width: 16, height: 16)
            .background(Color(uiColor: DeckProjectColor.color(for: projectId)), in: RoundedRectangle(cornerRadius: 4))
            .accessibilityHidden(true)
    }
}
