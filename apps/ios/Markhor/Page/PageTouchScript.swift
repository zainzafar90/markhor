import WebKit

/* quick taps stay clicks: no double-tap zoom */
enum PageTouchScript {
    static let source = """
    document.documentElement?.style.setProperty("touch-action", "manipulation", "important");
    """

    static func script() -> WKUserScript {
        WKUserScript(source: source, injectionTime: .atDocumentStart, forMainFrameOnly: false, in: .defaultClient)
    }
}
