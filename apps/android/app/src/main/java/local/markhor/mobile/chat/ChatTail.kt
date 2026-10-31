package local.markhor.mobile.chat

enum class TailMove { Stay, Follow, Pill }

/* reversed list: tail is item 0 */
fun atTail(firstVisibleIndex: Int, firstVisibleOffset: Int, slackPx: Int = 48): Boolean =
    firstVisibleIndex == 0 && firstVisibleOffset <= slackPx

fun tailMove(following: Boolean, grew: Boolean): TailMove = when {
    !grew -> TailMove.Stay
    following -> TailMove.Follow
    else -> TailMove.Pill
}

fun shouldLoadOlder(lastVisible: Int, total: Int, hasOlder: Boolean, loading: Boolean, margin: Int = 6): Boolean =
    hasOlder && !loading && total > 0 && lastVisible >= total - 1 - margin
