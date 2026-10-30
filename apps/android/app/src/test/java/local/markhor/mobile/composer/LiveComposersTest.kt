package local.markhor.mobile.composer

import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Test

class LiveComposersTest {
    private val live = LiveComposers<Any>()

    @Test
    fun aSwitchSharesTheComposerAndASecondSwitchStillDoes() {
        val first = live.acquire("a", {}) { Any() }
        val second = live.acquire("a", {}) { Any() }

        live.release("a")

        val third = live.acquire("a", {}) { Any() }

        assertSame(first, second)
        assertSame(first, third)
    }

    @Test
    fun leavingAChatForgetsItsComposer() {
        val first = live.acquire("a", {}) { Any() }

        live.release("a")

        assertNotSame(first, live.acquire("a", {}) { Any() })
    }
}
