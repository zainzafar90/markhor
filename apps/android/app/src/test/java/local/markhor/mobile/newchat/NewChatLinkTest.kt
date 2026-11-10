package local.markhor.mobile.newchat

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class NewChatLinkTest {
    @Test
    fun theLinkCarriesPromptAndProject() {
        val got = newChatPrefill("markhor://new?prompt=Fix%20the+build&project=p1")

        assertEquals(NewChatPrefill("Fix the build", "p1"), got)
    }

    @Test
    fun aBareLinkOpensAnEmptyChat() {
        assertEquals(NewChatPrefill("", null), newChatPrefill("markhor://new"))
    }

    @Test
    fun otherLinksAndBadEncodingGiveNothing() {
        assertNull(newChatPrefill("markhor://chat/abc"))
        assertNull(newChatPrefill("https://new?prompt=x"))
        assertNull(newChatPrefill("markhor://new?prompt=%zz"))
        assertNull(newChatPrefill(null))
    }

    @Test
    fun aLongPromptIsCappedAndControlsDropped() {
        val long = "a".repeat(PromptLimit + 50)
        val got = newChatPrefill("markhor://new?prompt=$long%00x")

        assertEquals(PromptLimit, got?.prompt?.length)
        assertEquals("hi\nthere", newChatPrefill("markhor://new?prompt=hi%0Athere%07")?.prompt)
    }

    @Test
    fun anOversizedLinkIsIgnored() {
        assertNull(newChatPrefill("markhor://new?prompt=" + "a".repeat(20_000)))
    }
}
