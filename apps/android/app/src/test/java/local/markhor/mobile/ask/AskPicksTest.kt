package local.markhor.mobile.ask

import local.markhor.mobile.core.QuestionChoice
import local.markhor.mobile.core.QuestionItem
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class AskPicksTest {
    private fun item(multi: Boolean) = QuestionItem(
        id = "q1",
        header = "",
        question = "Which?",
        options = listOf(QuestionChoice("a", ""), QuestionChoice("b", "")),
        multiSelect = multi,
        allowOther = true,
    )

    @Test
    fun singleSelectReplacesAndClearsOther() {
        val one = item(false)
        val picks = pickOption(typeOther(emptyMap(), one, "mine"), one, "a")

        assertEquals(listOf("a"), picks["q1"]?.labels)
        assertEquals("", picks["q1"]?.other)
        assertEquals(listOf("b"), pickOption(picks, one, "b")["q1"]?.labels)
    }

    @Test
    fun multiSelectToggles() {
        val many = item(true)
        val picks = pickOption(pickOption(emptyMap(), many, "a"), many, "b")

        assertEquals(listOf("a", "b"), picks["q1"]?.labels)
        assertEquals(listOf("b"), pickOption(picks, many, "a")["q1"]?.labels)
    }

    @Test
    fun answerNeedsAPickOrText() {
        val one = item(false)

        assertFalse(isComplete(listOf(one), emptyMap()))
        assertFalse(isComplete(listOf(one), typeOther(emptyMap(), one, "   ")))
        assertTrue(isComplete(listOf(one), typeOther(emptyMap(), one, "x")))
    }

    @Test
    fun otherIsTrimmedAndCapped() {
        val one = item(false)
        val picks = typeOther(emptyMap(), one, " ".repeat(3) + "y".repeat(OtherLimit + 50))

        assertEquals(OtherLimit, picks["q1"]?.other?.length)
        assertNull(toAnswers(listOf(one), pickOption(emptyMap(), one, "a")).first().other)
    }
}
