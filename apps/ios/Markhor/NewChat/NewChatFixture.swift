import Foundation

extension NewChatViewModel {
    func runFixture() async {
        guard fixture == "new-chat-start" || fixture == "new-chat-filled" else {
            return
        }

        text = "Add a dark mode toggle to the settings screen"

        if fixture == "new-chat-start" {
            await create()
        }
    }
}
