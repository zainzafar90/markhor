package local.markhor.mobile.chat

import org.junit.Assert.assertEquals
import org.junit.Test

class ChatLinksTest {
    @Test
    fun webLinksOpenExternally() {
        assertEquals(LinkTarget.Browser, decideLink("https://example.com/a").target)
        assertEquals(LinkTarget.Browser, decideLink("HTTP://example.com").target)
    }

    @Test
    fun chatLinkRoutesInApp() {
        assertEquals(LinkDecision(LinkTarget.Chat, "abc-1"), decideLink("markhor://chat/abc-1"))
    }

    @Test
    fun everythingElseIsBlocked() {
        listOf("javascript:alert(1)", "file:///etc/passwd", "intent://x#Intent;end", "markhor://pair?link=x", "markhor://chat/", "markhor://chat/a/b", "not a url", "")
            .forEach { assertEquals(it, LinkTarget.Blocked, decideLink(it).target) }
    }

    @Test
    fun relativeLinksAreFileCandidates() {
        assertEquals(LinkDecision(LinkTarget.File, path = "src/a.rs#L3"), decideLink("src/a.rs#L3"))
    }
}
