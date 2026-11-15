import WebKit

/* JavaScript-level only: content rules never see ICE */
enum PageRtcGuard {
    static let names = ["RTCPeerConnection", "webkitRTCPeerConnection", "RTCDataChannel"]

    static var source: String {
        let list = names.map { "\"\($0)\"" }.joined(separator: ",")

        return """
        (() => {
          for (const name of [\(list)]) {
            try { delete window[name]; } catch (_) {}
            try { Object.defineProperty(window, name, { value: undefined, writable: false, configurable: false }); } catch (_) {}
          }
        })();
        """
    }

    /* page world, every frame, before page scripts */
    static func script() -> WKUserScript {
        WKUserScript(source: source, injectionTime: .atDocumentStart, forMainFrameOnly: false, in: .page)
    }
}
