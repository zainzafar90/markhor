import SwiftUI
import UIKit

/* lucide subset (ISC) shipped as vector assets */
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

    var image: UIImage {
        UIImage(named: rawValue)?.withRenderingMode(.alwaysTemplate) ?? UIImage()
    }
}

extension Image {
    static func lucide(_ icon: LucideIcon) -> Image {
        Image(icon.rawValue).renderingMode(.template)
    }
}
