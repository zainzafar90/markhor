/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.deck

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import local.markhor.mobile.app.SettingsSheet
import local.markhor.mobile.app.Sheet
import local.markhor.mobile.app.MarkhorModel
import local.markhor.mobile.app.userText
import local.markhor.mobile.ask.AskApprovalSheet
import local.markhor.mobile.ask.AskQuestionSheet
import local.markhor.mobile.core.CoreException
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.newchat.NewChatSheet
import local.markhor.mobile.pair.AddServerSheet
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.ref
import local.markhor.mobile.usage.UsageSheet

@Composable
fun DeckScreen(model: MarkhorModel, sheet: Sheet, onSheet: (Sheet) -> Unit, onChat: (ChatRef) -> Unit, openRef: ChatRef? = null) {
    val inbox by model.inbox.collectAsState()
    val usage by model.usage.collectAsState()
    val notice by model.deckNotice.collectAsState()
    val scope = rememberCoroutineScope()
    var refreshing by remember { mutableStateOf(false) }
    var flash by remember { mutableStateOf<String?>(null) }
    val nowMs = rememberNow()
    val actions = rememberActions(model, onSheet, onChat) { flash = it }

    NewAskHaptics(inbox.cards)
    FlashClear(flash) { flash = null }

    Column(Modifier.fillMaxSize()) {
        DeckHeader(usage, inbox.connection, onUsage = { onSheet(Sheet.Usage) }, onNewChat = { onSheet(Sheet.NewChat()) }, onSettings = { onSheet(Sheet.Settings) })

        (flash ?: bannerText(inbox, notice))?.let { DeckBanner(it) }

        DeckRefresh(
            refreshing = refreshing,
            onRefresh = {
                scope.launch {
                    refreshing = true
                    model.refresh().onFailure { flash = failureText(it) }
                    refreshing = false
                }
            },
        ) {
            if (inbox.cards.isEmpty() && inbox.shelf.isEmpty() && inbox.away == null) {
                DeckEmpty()
            } else {
                DeckList(inbox, nowMs, actions, openRef, onCatchUp = { model.catchUp.start(inbox.away?.stops.orEmpty()) })
            }
        }
    }

    DeckSheets(model, sheet, inbox.cards + inbox.shelf, actions, flash = { flash = it }, onSheet = onSheet, onChat = onChat)
}

@Composable
private fun DeckSheets(
    model: MarkhorModel,
    sheet: Sheet,
    cards: List<InboxCard>,
    actions: DeckActions,
    flash: (String) -> Unit,
    onSheet: (Sheet) -> Unit,
    onChat: (ChatRef) -> Unit,
) {
    val usage by model.usage.collectAsState()
    val onClose = { onSheet(Sheet.None) }

    when (sheet) {
        Sheet.None -> Unit
        Sheet.Usage -> UsageSheet(usage, onClose)
        Sheet.Settings -> SettingsSheet(model, onClose, onAddServer = { onSheet(Sheet.AddServer) })
        Sheet.AddServer -> AddServerSheet(model, onClose)
        is Sheet.NewChat -> NewChatSheet(model, onClose, onCreated = { onClose(); onChat(it) }, fixture = sheet.fixture)
        is Sheet.Approval -> {
            val card = cards.firstOrNull { it.ref() == sheet.ref }

            AskApprovalSheet(model, sheet.ref, card?.title ?: "Approval", card?.projectName, card?.ask?.approvalId, onClose)
        }
        is Sheet.Stop -> cards.firstOrNull { it.ref() == sheet.ref }?.let { DeckStopSheet(model, it, flash, onClose) }
        is Sheet.Question -> AskQuestionSheet(model, sheet.ref, cards.firstOrNull { it.ref() == sheet.ref }, onClose)
        is Sheet.Peek -> cards.firstOrNull { it.ref() == sheet.ref }?.let { DeckPeekSheet(it, actions, onClose) }
    }
}

@Composable
private fun rememberNow(): Long {
    val now = remember { mutableLongStateOf(System.currentTimeMillis()) }

    LaunchedEffect(Unit) {
        while (true) {
            delay(30_000)
            now.longValue = System.currentTimeMillis()
        }
    }

    return now.longValue
}

@Composable
private fun FlashClear(flash: String?, clear: () -> Unit) {
    LaunchedEffect(flash) {
        if (flash != null) {
            delay(4_000)
            clear()
        }
    }
}

fun failureText(error: Throwable): String = (error as? CoreException)?.let(::userText) ?: "Something went wrong."
