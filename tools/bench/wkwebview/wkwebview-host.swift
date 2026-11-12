/* A WKWebView window driven by JSON lines on stdin. */
/* usage: wkwebview-host <init-script.js> [window offset in points] */
import AppKit
import WebKit

struct Command: Decodable {
    let id: Int
    let op: String
    let url: String?
    let body: String?
}

final class Host: NSObject, NSApplicationDelegate, WKNavigationDelegate {
    var window: NSWindow!
    var view: WKWebView!
    var pendingLoad: Int?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let config = WKWebViewConfiguration()
        /* a fresh store per launch: cold IndexedDB */
        config.websiteDataStore = .nonPersistent()

        if CommandLine.arguments.count > 1 {
            let path = CommandLine.arguments[1]

            do {
                let script = try String(contentsOfFile: path, encoding: .utf8)

                config.userContentController.addUserScript(
                    WKUserScript(
                        source: script, injectionTime: .atDocumentStart, forMainFrameOnly: true))
            } catch {
                FileHandle.standardError.write(Data("init script \(path): \(error)\n".utf8))
                exit(2)
            }
        }

        /* a second host must not hide the first */
        let offset = CommandLine.arguments.count > 2 ? Double(CommandLine.arguments[2]) ?? 0 : 0
        let frame = NSRect(x: 80 + offset, y: 80 + offset, width: 1280, height: 800)
        view = WKWebView(frame: frame, configuration: config)
        view.navigationDelegate = self
        window = NSWindow(
            contentRect: frame, styleMask: [.titled, .closable, .resizable], backing: .buffered,
            defer: false)
        window.title = "markhor bench (WKWebView)"
        window.contentView = view
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
        Thread { self.readCommands() }.start()
    }

    func readCommands() {
        while let line = readLine() {
            guard let data = line.data(using: .utf8),
                let command = try? JSONDecoder().decode(Command.self, from: data)
            else {
                reply(["id": -1, "ok": false, "error": "unreadable command"])
                continue
            }

            DispatchQueue.main.async { self.run(command) }
        }

        DispatchQueue.main.async { NSApp.terminate(nil) }
    }

    func run(_ command: Command) {
        switch command.op {
        case "load":
            guard let raw = command.url, let url = URL(string: raw) else {
                reply(["id": command.id, "ok": false, "error": "bad url"])
                return
            }
            pendingLoad = command.id
            view.load(URLRequest(url: url))
        case "eval":
            view.callAsyncJavaScript(
                command.body ?? "", arguments: [:], in: nil, in: .page
            ) { result in
                switch result {
                case .success(let value):
                    self.reply(["id": command.id, "ok": true, "value": value])
                case .failure(let error):
                    self.reply(["id": command.id, "ok": false, "error": "\(error)"])
                }
            }
        default:
            reply(["id": command.id, "ok": false, "error": "unknown op \(command.op)"])
        }
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        if let id = pendingLoad {
            pendingLoad = nil
            reply(["id": id, "ok": true, "value": NSNull()])
        }
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        if let id = pendingLoad {
            pendingLoad = nil
            reply(["id": id, "ok": false, "error": "\(error)"])
        }
    }

    func reply(_ message: [String: Any]) {
        let safe = JSONSerialization.isValidJSONObject(message)
            ? message : ["id": message["id"] ?? -1, "ok": false, "error": "unserializable value"]

        guard let data = try? JSONSerialization.data(withJSONObject: safe),
            let text = String(data: data, encoding: .utf8)
        else {
            FileHandle.standardError.write(Data("reply \(safe["id"] ?? -1) not sent\n".utf8))
            return
        }

        print(text)
        fflush(stdout)
    }
}

let app = NSApplication.shared
let host = Host()
app.delegate = host
app.setActivationPolicy(.regular)
app.run()
