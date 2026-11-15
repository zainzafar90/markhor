import WebKit

enum PageRulesError: Error {
    case noStore
    case notCompiled
}

/* every load the core's rules do not name is blocked */
enum PageContentRules {
    static let identifier = "markhor.page.rules.v1"
    static let failedText = "Could not prepare the page safely"

    @MainActor
    static func install(on web: WKWebView, pageURL: String) async throws {
        let json = try pageContentRuleList(pageUrl: pageURL)

        guard let store = WKContentRuleListStore.default() else {
            throw PageRulesError.noStore
        }

        guard let list = try await store.compileContentRuleList(forIdentifier: identifier, encodedContentRuleList: json) else {
            throw PageRulesError.notCompiled
        }

        let controller = web.configuration.userContentController

        controller.removeAllContentRuleLists()
        controller.add(list)
    }
}
