package local.markhor.mobile.chat

import java.net.URI

/* X7: only these schemes ever open */
enum class LinkTarget { Browser, Chat, Blocked }

data class LinkDecision(val target: LinkTarget, val chatId: String? = null)

fun decideLink(raw: String): LinkDecision {
    val uri = try {
        URI(raw.trim())
    } catch (_: java.net.URISyntaxException) {
        return LinkDecision(LinkTarget.Blocked)
    }

    return when (uri.scheme?.lowercase()) {
        "https", "http" -> LinkDecision(LinkTarget.Browser)
        "markhor", "zenro" -> chatLink(uri)
        else -> LinkDecision(LinkTarget.Blocked)
    }
}

private fun chatLink(uri: URI): LinkDecision {
    val id = uri.path.orEmpty().trim('/')

    return if (uri.host == "chat" && id.isNotEmpty() && '/' !in id) {
        LinkDecision(LinkTarget.Chat, id)
    } else {
        LinkDecision(LinkTarget.Blocked)
    }
}
