package local.markhor.mobile.usage

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.LimitLevel
import local.markhor.mobile.core.UsageLimit
import org.junit.Assert.assertEquals
import org.junit.Test

class UsageChartTest {
    private fun limit(label: String, percent: UInt) = UsageLimit("k", AgentKind.CLAUDE, label, percent, LimitLevel.OK, "1h 0m")

    @Test
    fun barsFollowThePercentAndStayInRange() {
        assertEquals(listOf(0.25f, 1f), chartFractions(listOf(limit("5h", 25u), limit("Week", 140u))))
    }

    @Test
    fun theSummaryReadsEachLimit() {
        assertEquals("5h 25 percent, Week 80 percent", chartSummary(listOf(limit("5h", 25u), limit("Week", 80u))))
    }
}
