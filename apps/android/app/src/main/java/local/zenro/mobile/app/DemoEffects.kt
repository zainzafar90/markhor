package local.zenro.mobile.app

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import local.zenro.mobile.core.AttentionAlert
import local.zenro.mobile.core.CardStatus
import local.zenro.mobile.core.InboxSnapshot

/* demo-only: --es screen away | catch-up | notify, once per launch */
@Composable
fun DemoEffects(model: ZenroModel, launch: Launch, inbox: InboxSnapshot) {
    var done by rememberSaveable { mutableStateOf(false) }
    val context = LocalContext.current
    val ready = launch.demo && inbox.cards.isNotEmpty()

    LaunchedEffect(ready, inbox.away != null) {
        if (!ready || done) {
            return@LaunchedEffect
        }

        when (launch.screen) {
            "away", "catch-up" -> if (inbox.away == null) model.demoAway(134u) else finishAway(model, launch, inbox)
            "notify" -> {
                val failed = inbox.cards.firstOrNull { it.status == CardStatus.FAILED }

                postAttention(context, listOfNotNull(failed?.let { AttentionAlert(it.id, it.title, true) }))
            }
        }

        done = launch.screen != "away" && launch.screen != "catch-up" || inbox.away != null
    }
}

private fun finishAway(model: ZenroModel, launch: Launch, inbox: InboxSnapshot) {
    if (launch.screen == "catch-up") {
        model.catchUp.start(inbox.away?.stops.orEmpty())
    }
}
