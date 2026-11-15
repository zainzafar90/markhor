package local.markhor.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import local.markhor.mobile.ask.Load
import local.markhor.mobile.ask.rememberLoad
import local.markhor.mobile.core.GalleryOpening
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.IconTap
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

fun galleryCountText(index: Int, count: Int): String = "${index + 1} / $count"

/* every image opens here; swipe between them */
@Composable
fun ChatGallery(opening: GalleryOpening, actions: ChatActions, onClose: () -> Unit) {
    val colors = Design.colors
    val pager = rememberPagerState(opening.start.toInt()) { opening.items.size }

    Dialog(onClose, DialogProperties(usePlatformDefaultWidth = false)) {
        Box(Modifier.fillMaxSize().background(colors.ground)) {
            HorizontalPager(pager, Modifier.fillMaxSize(), beyondViewportPageCount = 1, key = { opening.items[it].key }) { page ->
                GalleryPage(opening.items[page], actions)
            }

            IconTap(Icon.Close, "Close", onClose, Modifier.align(Alignment.TopEnd).statusBarsPadding())

            if (opening.items.size > 1) {
                ZText(
                    galleryCountText(pager.currentPage, opening.items.size),
                    TextKind.MetaStrong,
                    colors.text,
                    Modifier.align(Alignment.BottomCenter).navigationBarsPadding().padding(bottom = 16.dp)
                        .background(colors.raised, androidx.compose.foundation.shape.RoundedCornerShape(percent = 50))
                        .padding(horizontal = 12.dp, vertical = 6.dp),
                )
            }
        }
    }
}

@Composable
private fun GalleryPage(item: local.markhor.mobile.core.GalleryItem, actions: ChatActions) {
    val load by rememberLoad(item.key, { actions.galleryImage(item) }, ::failureMessage)

    Box(Modifier.fillMaxSize(), Alignment.Center) {
        when (val state = load) {
            Load.Loading -> ZText("Loading…", TextKind.Meta, Design.colors.muted)
            is Load.Failed -> ZText(state.message, TextKind.Body, Design.colors.muted, Modifier.padding(24.dp))
            is Load.Ready -> ZoomableImage(state.value, item.name)
        }
    }
}
