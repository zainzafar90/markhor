import WebKit

/* one factory for every page web view */
enum PageWebViewFactory {
    @MainActor
    static func make(navigation: WKNavigationDelegate, ui: WKUIDelegate) -> WKWebView {
        let configuration = WKWebViewConfiguration()

        configuration.websiteDataStore = .nonPersistent()
        configuration.allowsInlineMediaPlayback = true
        configuration.dataDetectorTypes = []
        configuration.preferences.javaScriptCanOpenWindowsAutomatically = false
        configuration.defaultWebpagePreferences.allowsContentJavaScript = true
        configuration.userContentController.addUserScript(PageRtcGuard.script())
        configuration.userContentController.addUserScript(PageTouchScript.script())

        let view = WKWebView(frame: .zero, configuration: configuration)

        view.navigationDelegate = navigation
        view.uiDelegate = ui
        view.allowsLinkPreview = false
        view.allowsBackForwardNavigationGestures = false
        view.isInspectable = false

        return view
    }

    /* no cookies, no credentials, never a cached copy */
    static func request(for url: URL) -> URLRequest {
        var request = URLRequest(url: url, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 30)

        request.httpShouldHandleCookies = false

        return request
    }
}
