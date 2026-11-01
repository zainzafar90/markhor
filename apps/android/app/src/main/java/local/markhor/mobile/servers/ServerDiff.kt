package local.markhor.mobile.servers

import local.markhor.mobile.core.ServerSummary

/* what the phone knows of its servers at one moment */
data class ServerView(val servers: List<ServerSummary>, val pairings: Set<String>, val tickets: Map<String, String>) {
    companion object {
        val Empty = ServerView(emptyList(), emptySet(), emptyMap())
    }
}

data class ServerDiff(val gone: List<ServerSummary>, val voided: Set<String>, val lostPairings: Set<String>)

/* a gone or re-paired server voids its open chats */
fun diffServers(old: ServerView, next: ServerView): ServerDiff {
    val gone = old.servers.filter { server -> next.servers.none { it.id == server.id } }
    val replaced = next.tickets.filter { (id, ticket) -> old.tickets[id]?.let { it != ticket } == true }.keys

    return ServerDiff(gone, gone.map { it.id }.toSet() + replaced, old.pairings - next.pairings)
}
