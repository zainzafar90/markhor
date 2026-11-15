import UIKit
import WebKit

/* the wall: every navigation, dialog and permission passes here */
@MainActor
final class PageWebCoordinator: NSObject, WKNavigationDelegate, WKUIDelegate {
    var allowedURL: URL
    let fileName: String
    var onAsk: (URL) -> Void = { _ in }
    var onExpired: () -> Void = {}
    var onStopped: (String) -> Void = { _ in }
    var onFinished: () -> Void = {}
    var present: (UIAlertController) -> Bool = { _ in false }
    private var failureIsOurs = false

    init(allowedURL: URL, fileName: String) {
        self.allowedURL = allowedURL
        self.fileName = fileName
    }

    func beginLoad() {
        failureIsOurs = false
    }

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        let decision = PageNavigationRules.decide(
            current: allowedURL, target: action.request.url,
            kind: PageNavigationRules.kind(of: action.navigationType),
            isMainFrame: action.targetFrame?.isMainFrame == true
        )

        guard decision == .allow, !action.shouldPerformDownload else {
            decisionHandler(.cancel)

            if decision == .ask, let url = action.request.url {
                onAsk(url)
            }

            return
        }

        decisionHandler(.allow)
    }

    func webView(_ webView: WKWebView, decidePolicyFor response: WKNavigationResponse, decisionHandler: @escaping (WKNavigationResponsePolicy) -> Void) {
        guard let url = response.response.url,
              PageNavigationRules.isOwnDocument(current: allowedURL, target: url, isMainFrame: response.isForMainFrame) else {
            return decisionHandler(.cancel)
        }

        let status = (response.response as? HTTPURLResponse)?.statusCode ?? 200

        guard status < 400, response.canShowMIMEType else {
            failureIsOurs = true
            decisionHandler(.cancel)

            return status == 404 ? onExpired() : onStopped(PagePlayerRules.stoppedText)
        }

        decisionHandler(.allow)
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        onFinished()
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        failed(error)
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        failed(error)
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        onStopped(PagePlayerRules.stoppedText)
    }

    private func failed(_ error: Error) {
        let code = (error as NSError).code

        guard !failureIsOurs, code != NSURLErrorCancelled else {
            failureIsOurs = false

            return
        }

        onStopped(PagePlayerRules.stoppedText)
    }

    func webView(_ webView: WKWebView, createWebViewWith configuration: WKWebViewConfiguration, for action: WKNavigationAction, windowFeatures: WKWindowFeatures) -> WKWebView? {
        if action.navigationType == .linkActivated, let url = action.request.url, PageNavigationRules.isWeb(url) {
            onAsk(url)
        }

        return nil
    }

    func webView(_ webView: WKWebView, requestMediaCapturePermissionFor origin: WKSecurityOrigin, initiatedByFrame frame: WKFrameInfo, type: WKMediaCaptureType, decisionHandler: @escaping (WKPermissionDecision) -> Void) {
        decisionHandler(.deny)
    }

    func webView(_ webView: WKWebView, requestDeviceOrientationAndMotionPermissionFor origin: WKSecurityOrigin, initiatedByFrame frame: WKFrameInfo, decisionHandler: @escaping (WKPermissionDecision) -> Void) {
        decisionHandler(.deny)
    }

    @available(iOS 18.4, *)
    func webView(_ webView: WKWebView, runOpenPanelWith parameters: WKOpenPanelParameters, initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping ([URL]?) -> Void) {
        completionHandler(nil)
    }

    func webView(_ webView: WKWebView, runJavaScriptAlertPanelWithMessage message: String, initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping () -> Void) {
        let alert = PageDialogs.alert(title: fileName, message: message, done: completionHandler)

        if !present(alert) {
            completionHandler()
        }
    }

    func webView(_ webView: WKWebView, runJavaScriptConfirmPanelWithMessage message: String, initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping (Bool) -> Void) {
        let alert = PageDialogs.confirm(title: fileName, message: message, done: completionHandler)

        if !present(alert) {
            completionHandler(false)
        }
    }

    func webView(_ webView: WKWebView, runJavaScriptTextInputPanelWithPrompt prompt: String, defaultText: String?, initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping (String?) -> Void) {
        let alert = PageDialogs.prompt(title: fileName, message: prompt, initial: defaultText, done: completionHandler)

        if !present(alert) {
            completionHandler(nil)
        }
    }
}
