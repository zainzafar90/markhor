package local.markhor.mobile.chat

import local.markhor.mobile.core.StepImages
import local.markhor.mobile.core.ToolLine
import local.markhor.mobile.core.ToolStatus
import local.markhor.mobile.design.Icon
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatToolGroupRulesTest {
    private fun tool(name: String, summary: String, status: ToolStatus = ToolStatus.DONE) =
        ToolLine("k-$summary", name, summary, status, true, StepImages(emptyList(), 0u), emptyList())

    @Test
    fun aPathReadsAsItsFileName() {
        assertEquals("Read features.png", stepWords(tool("Read", "/a/b/features.png")))
    }

    @Test
    fun runningSwitchesTheVerb() {
        assertEquals("Running cargo test", stepWords(tool("Bash", "cargo test", ToolStatus.RUNNING)))
        assertEquals("Ran cargo test", stepWords(tool("Bash", "cargo test")))
    }

    @Test
    fun emptyTargetsFallBackToAWord() {
        assertEquals("Edited a file", stepWords(tool("Edit", "")))
        assertEquals("Used Grep", stepWords(tool("Grep", "")))
    }

    @Test
    fun oneStepKeepsItsOwnWordsAndNoCurrent() {
        val summary = toolGroupSummary("1 step", listOf(tool("Bash", "ls", ToolStatus.RUNNING)))

        assertEquals("Running ls", summary.heading)
        assertNull(summary.current)
        assertTrue(summary.working)
    }

    @Test
    fun aRunKeepsTheCountAndNamesTheRunningStep() {
        val items = listOf(tool("Read", "a.rs"), tool("Edit", "b.rs", ToolStatus.RUNNING))
        val summary = toolGroupSummary("2 steps", items)

        assertEquals("2 steps", summary.heading)
        assertEquals("Editing b.rs", summary.current)
        assertEquals("2 steps · Editing b.rs", headText(summary, false))
        assertEquals("2 steps", headText(summary, true))
        assertEquals(Icon.List, summary.icon)
    }

    @Test
    fun failureIsReadAloudOnceAndOneKindKeepsItsIcon() {
        val items = listOf(tool("Bash", "a", ToolStatus.FAILED), tool("Bash", "b"))
        val summary = toolGroupSummary("2 steps", items)

        assertTrue(summary.failed)
        assertEquals(Icon.Terminal, summary.icon)
        assertEquals("2 steps, failed, collapsed", summary.accessibleLabel(false))
        assertFalse(summary.accessibleLabel(true).contains("collapsed"))
    }

    @Test
    fun longTextIsClippedBeforeTheMark() {
        assertEquals("short", clipStepText("short"))
        assertEquals(91, clipStepText("x".repeat(200)).length)
        assertEquals(null, moreImagesText(0u))
        assertEquals("+3", moreImagesText(3u))
    }
}
