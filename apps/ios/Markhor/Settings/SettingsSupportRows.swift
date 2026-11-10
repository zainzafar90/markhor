import SwiftUI
import UIKit

enum SettingsDiagnostics {
    static func text(app: String, core: String, system: String, device: String) -> String {
        "Markhor \(app)\nCore \(core)\niOS \(system)\nDevice \(device)"
    }
}

struct SettingsSupportRows: View {
    let app: String
    @State private var copied = false

    var body: some View {
        row(label: "Notification settings", icon: .chevronRight) { open(UIApplication.openNotificationSettingsURLString) }
        RowDivider()
        row(label: copied ? "Copied diagnostics" : "Copy diagnostics", icon: .copy) {
            UIPasteboard.general.string = SettingsDiagnostics.text(
                app: app, core: coreVersion(), system: UIDevice.current.systemVersion, device: UIDevice.current.model
            )
            copied = true
        }
    }

    private func row(label: String, icon: LucideIcon, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack {
                Text(label).font(.r4(16))
                Spacer()
                Image.lucide(icon).resizable().frame(width: 14, height: 14)
            }
            .padding(14)
            .foregroundStyle(Color.r4(\.text))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }

    private func open(_ address: String) {
        guard let url = URL(string: address) else {
            CoreLog.failed("settings-open", URLError(.badURL))
            return
        }

        UIApplication.shared.open(url)
    }
}
