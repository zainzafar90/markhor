package local.markhor.mobile.pullrequest

import local.markhor.mobile.core.PullRequestState

/* the server's own cap, in characters */
const val COMMENT_CAP = 64 * 1024

sealed interface CommentCheck {
    data class Ready(val text: String) : CommentCheck
    data object Empty : CommentCheck
    data object TooLong : CommentCheck
}

fun checkComment(raw: String): CommentCheck {
    val text = raw.trim()

    return when {
        text.isEmpty() -> CommentCheck.Empty
        text.codePointCount(0, text.length) > COMMENT_CAP -> CommentCheck.TooLong
        else -> CommentCheck.Ready(text)
    }
}

fun commentProblem(check: CommentCheck): String? = when (check) {
    CommentCheck.Empty -> "Write a comment first."
    CommentCheck.TooLong -> "That comment is too long."
    is CommentCheck.Ready -> null
}

/* closed and merged pull requests take no review */
fun canWrite(state: PullRequestState): Boolean =
    state == PullRequestState.OPEN || state == PullRequestState.DRAFT

fun buttonsEnabled(busy: Boolean): Boolean = !busy
