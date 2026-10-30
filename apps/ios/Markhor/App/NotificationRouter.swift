import UIKit
import UserNotifications

/* a tapped notice opens its chat through markhor://chat/<id> */
final class NotificationRouter: NSObject, UNUserNotificationCenterDelegate {
    func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        didReceive response: UNNotificationResponse,
        withCompletionHandler completionHandler: @escaping () -> Void
    ) {
        let link = response.notification.request.content.userInfo["url"] as? String

        DispatchQueue.main.async {
            if let link, let url = URL(string: link), AttentionNotice.isAppScheme(url.scheme), url.host == "chat" {
                UIApplication.shared.open(url)
            }

            completionHandler()
        }
    }

    /* open in the app: the inbox already shows it */
    func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification,
        withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void
    ) {
        completionHandler([])
    }
}
