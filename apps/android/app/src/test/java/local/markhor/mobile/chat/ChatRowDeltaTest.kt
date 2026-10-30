package local.markhor.mobile.chat

import org.junit.Assert.assertEquals
import org.junit.Test

class ChatRowDeltaTest {
    @Test
    fun removesFirstThenInsertsByAscendingIndex() {
        val plan = planDelta(listOf("a", "b", "c"), removed = listOf("b"), inserted = listOf("z" to 3, "y" to 0), updated = listOf("c"))

        assertEquals(listOf("y", "a", "c", "z"), plan.keys)
        assertEquals(listOf("z", "y", "c"), plan.fetch)
        assertEquals(setOf("b"), plan.drop)
    }

    @Test
    fun frontInsertsKeepOlderOrder() {
        val plan = planDelta(listOf("c", "d"), emptyList(), listOf("a" to 0, "b" to 1), emptyList())

        assertEquals(listOf("a", "b", "c", "d"), plan.keys)
    }

    @Test
    fun updatedKeyKeepsItsPlace() {
        val plan = planDelta(listOf("a", "b"), emptyList(), emptyList(), listOf("a"))

        assertEquals(listOf("a", "b"), plan.keys)
    }

    @Test
    fun outOfRangeIndexAppends() {
        assertEquals(listOf("a", "b"), planDelta(listOf("a"), emptyList(), listOf("b" to 9), emptyList()).keys)
    }

    @Test
    fun duplicateInsertIsIgnored() {
        assertEquals(listOf("a"), planDelta(listOf("a"), emptyList(), listOf("a" to 0), emptyList()).keys)
    }
}
