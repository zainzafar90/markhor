import UIKit

/* demo only: slow- names upload in steps, fail- names fail */
@MainActor
enum ChatUploadFixtures {
    static func send(_ chat: ChatViewController, failing: Bool) async {
        let names = failing ? ["slow-sunset.png", "slow-harbour.png", "fail-forest.png", "slow-desert.png"] : ["slow-sunset.png", "slow-harbour.png", "slow-forest.png", "slow-desert.png"]
        let items = names.enumerated().compactMap { index, name in
            picture(index).map { ComposerPickedItem.bytes($0, name: name, mime: "image/png") }
        }

        chat.viewModel.attach(items)
        try? await Task.sleep(nanoseconds: 400_000_000)
        chat.viewModel.edit("Here are the four options for the landing hero")
        chat.viewModel.send(mode: .queue)
    }

    private static func picture(_ index: Int) -> Data? {
        let tints: [(UIColor, UIColor)] = [
            (UIColor(red: 0.96, green: 0.52, blue: 0.30, alpha: 1), UIColor(red: 0.30, green: 0.16, blue: 0.40, alpha: 1)),
            (UIColor(red: 0.30, green: 0.62, blue: 0.78, alpha: 1), UIColor(red: 0.08, green: 0.20, blue: 0.34, alpha: 1)),
            (UIColor(red: 0.42, green: 0.70, blue: 0.40, alpha: 1), UIColor(red: 0.08, green: 0.26, blue: 0.16, alpha: 1)),
            (UIColor(red: 0.90, green: 0.76, blue: 0.46, alpha: 1), UIColor(red: 0.52, green: 0.30, blue: 0.16, alpha: 1)),
        ]
        let size = CGSize(width: 800, height: 600)
        let pair = tints[index % tints.count]

        return UIGraphicsImageRenderer(size: size).pngData { context in
            let colors = [pair.0.cgColor, pair.1.cgColor] as CFArray

            guard let gradient = CGGradient(colorsSpace: CGColorSpaceCreateDeviceRGB(), colors: colors, locations: [0, 1]) else {
                return
            }

            context.cgContext.drawLinearGradient(gradient, start: .zero, end: CGPoint(x: 0, y: size.height), options: [])
            UIColor.white.withAlphaComponent(0.22).setFill()
            context.cgContext.fillEllipse(in: CGRect(x: 120 + CGFloat(index) * 90, y: 90, width: 220, height: 220))
        }
    }
}
