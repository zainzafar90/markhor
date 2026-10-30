package local.markhor.mobile.app

import local.markhor.mobile.core.AttentionAlert
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.deck.card
import android.app.NotificationManager
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class AttentionNoticesTest {
    private val asked = AttentionAlert("c1", false, "k1", "p1")
    private val failed = AttentionAlert("c1", true, "k2", "p1")

    @Test
    fun noticeIsAFixedTitleAndAGenericStatusLine() {
        assertEquals("Markhor", NOTICE_TITLE)
        assertEquals("A chat failed", noticeText(failed))
        assertEquals("A chat needs you", noticeText(asked))
    }

    @Test
    fun noticeCarriesNoTextFromTheChat() {
        val shown = listOf(NOTICE_TITLE, noticeText(asked), noticeText(failed)).joinToString(" ")

        assertFalse(shown.contains("billing"))
        assertTrue(AttentionAlert::class.java.declaredFields.none { it.name == "title" })
    }

    @Test
    fun tapOpensTheChatOnlyForItsOwnPairing() {
        val link = noticeLink("abc", "p1")

        assertEquals("markhor://chat/abc?p=p1", link)
        assertEquals("abc", chatIdFor(link, "p1"))
        assertNull(chatIdFor(link, "p2"))
        assertNull(chatIdFor(link, null))
        assertEquals("abc", chatIdFor("zenro://chat/abc?p=p1", "p1"))
        assertEquals("abc", chatIdFor("markhor://chat/abc", "p1"))
        assertEquals("abc", chatIdFor("zenro://chat/abc", "p2"))
        assertNull(chatIdFor("markhor://chat/abc", null))
        assertNull(chatIdFor("markhor://pair/abc?p=p1", "p1"))
    }

    @Test
    fun aBlockedChannelIsNotTold() {
        assertTrue(channelBlocked(NotificationManager.IMPORTANCE_NONE))
        assertFalse(channelBlocked(NotificationManager.IMPORTANCE_DEFAULT))
        assertFalse(channelBlocked(null))
    }

    @Test
    fun permissionIsOwedOnlyOnceAfterLeavingWhileRunning() {
        assertTrue(permissionOwed(leftWhileRunning = true, asked = false))
        assertFalse(permissionOwed(leftWhileRunning = true, asked = true))
        assertFalse(permissionOwed(leftWhileRunning = false, asked = false))
    }

    @Test
    fun aRunningChatOnTheShelfCountsAsRunning() {
        val shelved = emptyInbox().copy(cards = listOf(card("a", CardStatus.DONE)), shelf = listOf(card("b", CardStatus.WORKING)))
        val quiet = emptyInbox().copy(cards = listOf(card("a", CardStatus.DONE)), shelf = listOf(card("b", CardStatus.IDLE)))

        assertTrue(chatRunning(shelved))
        assertFalse(chatRunning(quiet))
    }

    @Test
    fun checksRunOnlyWhilePairedAndNotInTheDemo() {
        assertTrue(shouldScheduleChecks(paired = true, demo = false))
        assertFalse(shouldScheduleChecks(paired = false, demo = false))
        assertFalse(shouldScheduleChecks(paired = true, demo = true))
    }

    @Test
    fun theFirstCheckWaitsOnePeriod() {
        assertEquals(15L, CHECK_EVERY_MINUTES)
        assertEquals(15L * 60_000, attentionRequest().workSpec.initialDelay)
    }
}
