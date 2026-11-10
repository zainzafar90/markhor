package local.markhor.mobile.pullrequest

import local.markhor.mobile.core.PullRequestRow

/* a newer row replaces its older twin in place */
fun mergePages(older: List<PullRequestRow>, newer: List<PullRequestRow>): List<PullRequestRow> {
    val fresh = newer.associateBy { it.number }
    val seen = HashSet<ULong>()
    val kept = older.filter { it.number !in fresh }

    return (kept + newer).filter { seen.add(it.number) }
}

fun canLoadMore(refreshing: Boolean, loadingMore: Boolean): Boolean = !refreshing && !loadingMore
