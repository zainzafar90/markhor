package local.markhor.mobile.ask

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow

/* latches true once the whole summary has been on screen */
class ReachedEnd(val scroll: ScrollState, reached: Boolean) {
    val value: Boolean = reached
}

@Composable
fun rememberReachedEnd(key: Any): ReachedEnd {
    val scroll = rememberScrollState()
    var reached by remember(key) { mutableStateOf(false) }

    LaunchedEffect(scroll, key) {
        snapshotFlow { scroll.canScrollForward }.collect { more ->
            if (!more) {
                reached = true
            }
        }
    }

    return ReachedEnd(scroll, reached)
}
