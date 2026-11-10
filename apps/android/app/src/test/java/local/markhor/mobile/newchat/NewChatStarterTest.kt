package local.markhor.mobile.newchat

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.ResumedNewChat
import local.markhor.mobile.servers.ChatRef
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class NewChatStarterTest {
    private val input = StartInput("s", "p", AgentKind.CLAUDE, "hello")
    private val opened = mutableListOf<ChatRef>()
    private val starter = NewChatStarter(CoroutineScope(Dispatchers.Unconfined)) { opened += it }

    @Test
    fun aStartInFlightHoldsItsInputAndRefusesASecondOne() {
        val gate = CompletableDeferred<Result<String>>()
        var calls = 0

        starter.begin(input) { calls += 1; gate.await() }
        starter.begin(input.copy(text = "again")) { calls += 1; Result.success("other") }

        assertEquals(1, calls)
        assertEquals(StartPhase.Running(input), starter.phase.value)

        gate.complete(Result.success("chat-1"))

        assertEquals(StartPhase.Created(input, "chat-1"), starter.phase.value)
        starter.consume()
        assertEquals(StartPhase.Idle, starter.phase.value)
    }

    @Test
    fun aFailureKeepsTheInputForTheForm() {
        val boom = IllegalStateException("no")

        starter.begin(input) { Result.failure(boom) }

        assertEquals(StartPhase.Failed(input, boom), starter.phase.value)
    }

    @Test
    fun aSheetClosedByTheUserWhileStartingStillOpensTheChat() {
        val gate = CompletableDeferred<Result<String>>()

        starter.begin(input) { gate.await() }
        starter.orphan()
        gate.complete(Result.success("chat-2"))

        assertEquals(listOf(ChatRef("s", "chat-2")), opened)
        assertTrue(starter.phase.value is StartPhase.Idle)
    }

    @Test
    fun aSendThatFailsAfterTheSheetClosedDropsItsStagedChat() {
        val gate = CompletableDeferred<Result<String>>()
        var dropped = 0

        starter.begin(input) { gate.await() }
        starter.orphan { dropped++ }
        gate.complete(Result.failure(IllegalStateException("down")))

        assertEquals(1, dropped)
        assertTrue(opened.isEmpty())
    }

    @Test
    fun aRestoredSheetShowsTheSavedStartAndRefusesANewOne() {
        val gate = CompletableDeferred<Result<String>>()
        val saved = ResumedNewChat("chat-9", "hello", "p", AgentKind.CLAUDE, emptyList(), null, null, null)
        var created = 0

        assertTrue(resumeStart(starter, saved, "s") { gate.await() })
        starter.begin(input.copy(text = "typed again")) { created += 1; Result.success("second") }

        assertEquals(StartPhase.Running(input), starter.phase.value)
        assertEquals(0, created)

        gate.complete(Result.success("chat-9"))

        assertEquals(StartPhase.Created(input, "chat-9"), starter.phase.value)
    }

    @Test
    fun nothingSavedStartsNothing() {
        assertEquals(false, resumeStart(starter, null, "s") { Result.success("x") })
        assertEquals(StartPhase.Idle, starter.phase.value)
    }
}
