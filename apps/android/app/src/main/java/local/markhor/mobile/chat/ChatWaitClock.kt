package local.markhor.mobile.chat

import local.markhor.mobile.core.WaitState

/* what the line says, before core words it */
sealed class WaitPhrase {
    object Queued : WaitPhrase()
    data class Word(val turn: String, val elapsedMs: Long) : WaitPhrase()
    data class Compacting(val elapsedS: Long) : WaitPhrase()
    data class Thinking(val elapsedS: Long, val thoughtS: Long, val idleMs: Long) : WaitPhrase()
}

/* turn and thought times, kept locally */
class ChatWaitClock(now: Long) {
    private var turn: String? = null
    private var started = now
    private var thinkStarted: Long? = null
    private var thinkChanged = now
    private var thinkSize = 0L
    private var compactStarted = now

    var state: WaitState = WaitState.None
        private set

    fun observe(next: WaitState, now: Long) {
        if (next is WaitState.Compacting && state !is WaitState.Compacting) {
            compactStarted = now
        }

        state = next

        when (next) {
            WaitState.None, WaitState.Queued -> {
                turn = null
                thinkStarted = null
            }
            is WaitState.Word -> {
                begin(next.turn, now)
                thinkStarted = null
            }
            is WaitState.Thinking -> {
                begin(next.turn, now)
                think(next.size.toLong(), now)
            }
            is WaitState.Compacting -> {
                begin(next.turn, now)
                thinkStarted = null
            }
        }
    }

    fun phrase(now: Long): WaitPhrase? {
        val elapsed = maxOf(0, now - started)

        return when (val current = state) {
            WaitState.None -> null
            WaitState.Queued -> WaitPhrase.Queued
            is WaitState.Word -> WaitPhrase.Word(current.turn, elapsed)
            is WaitState.Compacting -> WaitPhrase.Compacting(maxOf(0, now - compactStarted) / 1000)
            is WaitState.Thinking -> {
                val thought = thinkStarted?.let { maxOf(0, thinkChanged - it) } ?: 0

                WaitPhrase.Thinking(elapsed / 1000, (thought + 500) / 1000, maxOf(0, now - thinkChanged))
            }
        }
    }

    private fun begin(id: String, now: Long) {
        if (turn == id) {
            return
        }

        turn = id
        started = now
    }

    private fun think(size: Long, now: Long) {
        if (thinkStarted == null) {
            thinkStarted = now
            thinkChanged = now
            thinkSize = size
        } else if (size != thinkSize) {
            thinkSize = size
            thinkChanged = now
        }
    }
}
