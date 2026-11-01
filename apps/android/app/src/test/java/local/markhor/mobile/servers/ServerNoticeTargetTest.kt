package local.markhor.mobile.servers

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ServerNoticeTargetTest {
    private val servers = mapOf("p1" to "s1", "p2" to "s2")
    private val lookup = { pairing: String -> servers[pairing] }

    @Test
    fun linksCarryTheChatAndItsPairing() {
        assertEquals("markhor://chat/abc?p=p1", noticeLink("abc", "p1"))
    }

    @Test
    fun aTapOpensTheChatOnItsOwnServer() {
        assertEquals(ChatRef("s1", "abc"), noticeTarget("markhor://chat/abc?p=p1", lookup, "s2"))
        assertEquals(ChatRef("s2", "abc"), noticeTarget("markhor://chat/abc?p=p2", lookup, "s1"))
    }

    @Test
    fun aGoneServerOpensNothing() {
        assertNull(noticeTarget("markhor://chat/abc?p=gone", lookup, "s1"))
    }

    @Test
    fun anUntaggedLinkUsesTheFallbackServer() {
        assertEquals(ChatRef("s1", "abc"), noticeTarget("markhor://chat/abc", lookup, "s1"))
        assertNull(noticeTarget("markhor://chat/abc", lookup, null))
    }

    @Test
    fun otherLinksOpenNothing() {
        assertNull(noticeTarget("markhor://pair/abc?p=p1", lookup, "s1"))
        assertNull(noticeTarget("https://chat/abc?p=p1", lookup, "s1"))
        assertNull(noticeTarget("markhor://chat/?p=p1", lookup, "s1"))
        assertNull(noticeTarget("markhor://chat/a/b?p=p1", lookup, "s1"))
    }

    @Test
    fun theSameChatOnTwoServersGetsTwoNoticeTags() {
        assertEquals("p1:abc", noticeTag("abc", "p1"))
        assertNotEquals(noticeTag("abc", "p1"), noticeTag("abc", "p2"))
    }

    @Test
    fun clearingOneServerLeavesTheOthersNotices() {
        val tags = listOf(noticeTag("abc", "p1"), noticeTag("abc", "p2"), noticeTag("def", "p1"))

        assertEquals(listOf("p1:abc", "p1:def"), tags.filter { tagBelongs(it, setOf("p1")) })
        assertEquals(emptyList<String>(), tags.filter { tagBelongs(it, emptySet()) })
    }
}
