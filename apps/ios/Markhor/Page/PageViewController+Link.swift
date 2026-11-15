import WebKit

extension PageViewController {
    func openLink() {
        guard PagePlayerRules.canPlayHere else {
            return show(.unsupported)
        }

        work?.cancel()
        show(.loading)
        work = Task { [weak self] in
            guard let self else {
                return
            }

            do {
                let opened = try await loader.open()

                guard !Task.isCancelled else {
                    return
                }

                PageCardMemory.remember(title: opened.title, for: memoryKey)
                chrome.show(title: PagePlayerRules.cardTitle(fileName: fileName, openedTitle: opened.title))
                link = opened
                load(opened)
                armRenewal(opened)
            } catch {
                guard !Task.isCancelled else {
                    return
                }

                refuse(PagePlayerRules.outcome(for: error))
            }
        }
    }

    func refuse(_ outcome: PageState) {
        if outcome == .unavailable {
            PageCardMemory.markRefused(memoryKey)
        }

        show(outcome)
    }

    func load(_ opened: PageLink) {
        coordinator.beginLoad()

        if let demoHTML {
            coordinator.allowedURL = Self.blank
            web?.loadHTMLString(demoHTML, baseURL: nil)

            return
        }

        guard let url = URL(string: opened.url), let web else {
            return refuse(.stopped(PagePlayerRules.stoppedText))
        }

        coordinator.allowedURL = url

        guard rulesFor == opened.url else {
            return prepare(web, opened.url)
        }

        web.load(PageWebViewFactory.request(for: url))
    }

    /* nothing loads until the rule list is in */
    func prepare(_ web: WKWebView, _ pageURL: String) {
        work = Task { [weak self] in
            do {
                try await PageContentRules.install(on: web, pageURL: pageURL)
            } catch {
                self?.refuse(.stopped(PageContentRules.failedText))

                return
            }

            guard !Task.isCancelled, let self, let link else {
                return
            }

            rulesFor = pageURL
            load(link)
        }
    }

    func armRenewal(_ opened: PageLink) {
        renewal?.cancel()
        renewal = Task { [weak self] in
            try? await Task.sleep(nanoseconds: UInt64(PagePlayerRules.renewDelay(expiresIn: opened.expiresInSecs) * 1_000_000_000))

            guard !Task.isCancelled, let self else {
                return
            }

            _ = try? await loader.renew(opened.linkId)
        }
    }

    func expired() {
        guard !retriedExpiry else {
            return refuse(.unavailable)
        }

        retriedExpiry = true
        link = nil
        openLink()
    }
}
