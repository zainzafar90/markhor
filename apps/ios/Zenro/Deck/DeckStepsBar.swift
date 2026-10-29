import UIKit

/* flat progress track with a mono fraction */
final class DeckStepsBar: UIStackView {
    private let track = UIView()
    private let fill = UIView()
    private let label = UILabel()
    private var fraction: CGFloat = 0

    override init(frame: CGRect) {
        super.init(frame: frame)
        axis = .horizontal
        alignment = .center
        spacing = 6
        track.backgroundColor = .r4(\.strongLine)
        fill.backgroundColor = .r4(\.working)
        track.layer.cornerRadius = 1.5
        fill.layer.cornerRadius = 1.5
        track.addSubview(fill)
        label.font = R4Font.mono(12, .regular, style: .footnote)
        label.textColor = .r4(\.faint)
        track.translatesAutoresizingMaskIntoConstraints = false
        addArrangedSubview(track)
        addArrangedSubview(label)

        NSLayoutConstraint.activate([
            track.widthAnchor.constraint(equalToConstant: 40),
            track.heightAnchor.constraint(equalToConstant: 3),
        ])
    }

    required init(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(done: UInt32, total: UInt32) {
        isHidden = total == 0
        label.text = "\(done)/\(total)"
        fraction = total == 0 ? 0 : min(CGFloat(done) / CGFloat(total), 1)
        setNeedsLayout()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        fill.frame = CGRect(x: 0, y: 0, width: track.bounds.width * fraction, height: 3)
    }
}
