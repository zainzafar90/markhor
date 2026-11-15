package local.markhor.mobile.design

import local.markhor.mobile.core.StepImages
import local.markhor.mobile.core.ToolLine
import local.markhor.mobile.core.ToolStatus
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DesignToolDisplayTest {
    private fun line(status: ToolStatus) = ToolLine("k", "Bash", "ls", status, true, StepImages(emptyList(), 0u), emptyList())

    @Test
    fun showAllKeepsEveryGroup() {
        assertFalse(hidesTools(ToolDisplay.ShowAll, listOf(line(ToolStatus.DONE))))
    }

    @Test
    fun hideSuccessfulKeepsRunningAndFailedGroups() {
        assertTrue(hidesTools(ToolDisplay.HideSuccessful, listOf(line(ToolStatus.DONE), line(ToolStatus.DONE))))
        assertFalse(hidesTools(ToolDisplay.HideSuccessful, listOf(line(ToolStatus.DONE), line(ToolStatus.RUNNING))))
        assertFalse(hidesTools(ToolDisplay.HideSuccessful, listOf(line(ToolStatus.FAILED))))
    }

    @Test
    fun hideAllStillShowsFailures() {
        assertTrue(hidesTools(ToolDisplay.HideAll, listOf(line(ToolStatus.RUNNING))))
        assertFalse(hidesTools(ToolDisplay.HideAll, listOf(line(ToolStatus.DONE), line(ToolStatus.FAILED))))
    }
}
