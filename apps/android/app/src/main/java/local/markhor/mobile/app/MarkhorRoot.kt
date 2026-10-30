package local.markhor.mobile.app

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.core.InboxSnapshot
import local.markhor.mobile.chat.ChatScreen
import local.markhor.mobile.composer.ComposerModel
import local.markhor.mobile.composer.LiveComposers
import local.markhor.mobile.deck.CatchUpBar
import local.markhor.mobile.deck.DeckScreen
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.MarkhorTheme
import local.markhor.mobile.pair.PairScreen

@Composable
fun MarkhorRoot(model: MarkhorModel, launch: Launch) {
    val appearance by model.settings.appearance.collectAsState()

    MarkhorTheme(appearance) {
        Column(Modifier.fillMaxSize().background(Design.colors.ground).safeDrawingPadding()) {
            CatchUpBar(model.catchUp)
            Box(Modifier.weight(1f).fillMaxWidth()) { RootContent(model, launch) }
        }
    }
}

@Composable
private fun RootContent(model: MarkhorModel, launch: Launch) {
    val inbox by model.inbox.collectAsState()
    val startError by model.startError.collectAsState()
    var forcePair by rememberSaveable { mutableStateOf(launch.screen == "pair") }
    var sheetText by rememberSaveable { mutableStateOf("") }
    val sheet = decodeSheet(sheetText)
    var routed by rememberSaveable { mutableStateOf(false) }

    LaunchedEffect(inbox.cards.isNotEmpty(), routed) {
        val target = sheetForScreen(launch.screen, inbox)

        if (!routed && target != null && inbox.connection != ConnectionState.UNPAIRED) {
            sheetText = target.encode()
            routed = true
        }
    }

    DemoEffects(model, launch, inbox)

    when {
        startError != null -> StartFailure(startError.orEmpty())
        routeFor(inbox.connection, forcePair) == Route.Pair -> PairScreen(model, onPaired = { forcePair = false })
        routeFor(inbox.connection, forcePair) == Route.Deck -> DeckOrChat(model, launch, sheet, inbox) { sheetText = it.encode() }
    }
}

/* one stack: the inbox keeps its scroll while a chat is open */
@Composable
private fun DeckOrChat(model: MarkhorModel, launch: Launch, sheet: Sheet, inbox: InboxSnapshot, onSheet: (Sheet) -> Unit) {
    val holder = rememberSaveableStateHolder()
    val target by model.chatTarget.collectAsState()
    var chatId by rememberSaveable { mutableStateOf(if (launch.lab) LAB_CHAT else null) }

    LaunchedEffect(target) {
        target?.let {
            chatId = it
            model.chatTarget.value = null
        }
    }

    val staged = remember(launch.screen, inbox.cards.isNotEmpty()) { fixtureChat(launch.screen, inbox) }

    LaunchedEffect(staged) {
        staged?.let { chatId = it.second }
    }

    val open = chatId
    val wide = LocalConfiguration.current.screenWidthDp >= SPLIT_DP
    val live = remember { LiveComposers<ComposerModel>() }

    if (wide) {
        SplitPanes(model, launch, sheet, onSheet, open, staged, holder, { chatId = it }, live)
    } else if (open == null) {
        holder.SaveableStateProvider("deck") { DeckScreen(model, sheet, onSheet, onChat = { chatId = it }) }
    } else {
        ChatScreen(model, open, launch.probe, staged?.takeIf { it.second == open }?.first, onBack = { chatId = null }, onOpenChat = { chatId = it }, live = live)
    }
}

/* two columns from this width, as on iPad */
private const val SPLIT_DP = 700

private const val LAB_CHAT = "lab-600"
