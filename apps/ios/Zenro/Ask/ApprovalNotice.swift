import SwiftUI

/* the one line above the buttons: why Allow is off, or an error */
struct ApprovalNotice: View {
    let detail: ApprovalDetail
    let reachedEnd: Bool
    let connection: ConnectionState
    let error: String?

    var body: some View {
        if let text = message {
            HStack(alignment: .top, spacing: 8) {
                icon.frame(width: 16, height: 16).padding(.top, 2)
                Text(text).font(.r4(14)).foregroundStyle(tone).fixedSize(horizontal: false, vertical: true)
                Spacer(minLength: 0)
            }
            .accessibilityElement(children: .combine)
        }
    }

    private var message: String? {
        if let error {
            return error
        }

        if detail.allowBlocked == .tooLong {
            return "Too long to check on the phone; open it on the Mac"
        }

        if detail.allowBlocked == .notLive || connection != .connected {
            return "Not connected. Allow is off until the link is back."
        }

        return reachedEnd ? nil : "Scroll to the end of the command to turn on Allow."
    }

    private var warns: Bool {
        error != nil || detail.allowBlocked != nil || connection != .connected
    }

    private var tone: Color {
        warns ? .r4(\.needsYou) : .r4(\.muted)
    }

    private var icon: some View {
        (warns ? Image.lucide(.shieldAlert) : Image.lucide(.arrowDown))
            .resizable()
            .foregroundStyle(tone)
    }
}
