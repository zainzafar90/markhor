package local.markhor.mobile.pullrequest

import local.markhor.mobile.core.PullRequestChecks
import local.markhor.mobile.core.PullRequestRow
import local.markhor.mobile.core.PullRequestStackPlace
import local.markhor.mobile.core.PullRequestState

fun stateText(state: PullRequestState): String = when (state) {
    PullRequestState.OPEN -> "Open"
    PullRequestState.DRAFT -> "Draft"
    PullRequestState.MERGED -> "Merged"
    PullRequestState.CLOSED -> "Closed"
}

fun checksText(checks: PullRequestChecks?): String? = when (checks) {
    PullRequestChecks.PASSING -> "Checks passing"
    PullRequestChecks.FAILING -> "Checks failing"
    PullRequestChecks.PENDING -> "Checks running"
    null -> null
}

/* "Stack 2 of 3" */
fun stackText(place: PullRequestStackPlace?): String? = place?.let { "Stack ${it.position} of ${it.total}" }

/* "#12 by sam" */
fun bylineText(number: ULong, author: String): String =
    if (author.isEmpty()) "#$number" else "#$number by $author"

fun detailText(row: PullRequestRow): String =
    listOfNotNull(bylineText(row.number, row.author), stateText(row.state), checksText(row.checks), stackText(row.stack)).joinToString(" · ")
