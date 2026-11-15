package local.markhor.mobile.chat

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatImageGridLayoutTest {
    @Test
    fun noImagesOrNoWidthPlansNothing() {
        assertTrue(ImageGridLayout.plan(0, 300f).cells.isEmpty())
        assertTrue(ImageGridLayout.plan(3, 0f).cells.isEmpty())
    }

    @Test
    fun oneImageKeepsItsClampedShape() {
        val wide = ImageGridLayout.plan(1, 400f, aspect = 3f)
        val tall = ImageGridLayout.plan(1, 400f, aspect = 0.1f)

        assertEquals(220f, wide.width, 0.01f)
        assertEquals(220f / (16f / 9f), wide.height, 0.01f)
        assertEquals(220f, tall.height, 0.01f)
        assertEquals(220f * 0.75f, tall.width, 0.01f)
    }

    @Test
    fun columnsFollowTheCount() {
        assertEquals(listOf(1, 2, 3, 2, 3, 3), (1..6).map(ImageGridLayout::columns))
    }

    @Test
    fun fourMakeTwoByTwoOfEqualSquares() {
        val plan = ImageGridLayout.plan(4, 300f)

        assertEquals(4, plan.cells.size)
        assertEquals(plan.width, plan.height, 0.01f)
        assertEquals(plan.cells[0].width, plan.cells[3].height, 0.01f)
    }

    @Test
    fun overSixShowsSixAndCountsTheRestOnTheLastTile() {
        val plan = ImageGridLayout.plan(10, 300f)

        assertEquals(6, plan.cells.size)
        assertEquals(4, plan.cells.last().hidden)
        assertEquals(0, plan.cells.first().hidden)
    }

    @Test
    fun narrowWidthShrinksTheGrid() {
        assertEquals(200f, ImageGridLayout.plan(3, 200f).width, 0.01f)
    }

    @Test
    fun onlyOutlineCornersRound() {
        val corners = outerCorners(0, 4)

        assertTrue(corners.topStart)
        assertFalse(corners.topEnd)
        assertFalse(corners.bottomStart)
        assertFalse(corners.bottomEnd)
        assertTrue(outerCorners(3, 4).bottomEnd)
    }
}
