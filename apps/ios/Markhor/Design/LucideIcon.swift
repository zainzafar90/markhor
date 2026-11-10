import SwiftUI
import UIKit

enum LucideIcon: String {
    case sliders = "lucide-sliders"
    case chevronRight = "lucide-chevron-right"
    case chevronDown = "lucide-chevron-down"
    case close = "lucide-x"
    case check = "lucide-check"
    case arrowDown = "lucide-arrow-down"
    case clipboard = "lucide-clipboard"
    case scan = "lucide-scan"
    case archive = "lucide-archive"
    case eye = "lucide-eye"
    case terminal = "lucide-terminal"
    case help = "lucide-circle-help"
    case link = "lucide-link"
    case shieldAlert = "lucide-shield-alert"
    case arrowLeft = "lucide-arrow-left"
    case arrowUp = "lucide-arrow-up"
    case paperclip = "lucide-paperclip"
    case square = "lucide-square"
    case file = "lucide-file"
    case folder = "lucide-folder"
    case image = "lucide-image"
    case images = "lucide-images"
    case wrench = "lucide-wrench"
    case copy = "lucide-copy"
    case plus = "lucide-plus"
    case mic = "lucide-mic"
    case laptop = "lucide-laptop"
    case server = "lucide-server"
    case gitBranch = "lucide-git-branch"

    var image: UIImage {
        UIImage(named: rawValue)?.withRenderingMode(.alwaysTemplate) ?? UIImage()
    }
}

extension Image {
    static func lucide(_ icon: LucideIcon) -> Image {
        Image(icon.rawValue).renderingMode(.template)
    }
}
